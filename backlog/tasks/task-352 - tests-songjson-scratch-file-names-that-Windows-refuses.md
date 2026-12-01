---
id: TASK-352
title: 'tests: songjson scratch file names that Windows refuses'
status: To Do
assignee:
  - '@agent-chore'
created_date: '2026-12-01T14:35:00Z'
labels:
  - tests
milestone: m-5
dependencies: []
references:
  - crates/orb-cli/tests/songjson.rs
priority: high
type: bug
ordinal: 320700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: CI run 46661039398 (main 7d62d92, 2026-12-01) fails on Windows, in clippy and test (windows-latest): `a_slide_on_the_last_step_ties_over_the_bar_line` (crates/orb-cli/tests/songjson.rs, added by task-344) panics at songjson.rs:726 with "Os { code: 123, kind: InvalidFilename }". The test names its scratch files `format!("slide{last}{change}").replace('~', "s")`, where `change` is a JSON fragment (`, "2.1": {"pattern": "A2"}`) holding quotes and colons, which Windows refuses in file names. Linux and macOS accept them, so it passed locally.

Fix (songjson.rs, about line 777): build the name from the flag, not the JSON text, e.g. `format!("slide{}{}", last.replace('~', "s"), if change { "_change" } else { "" })`, keeping the JSON fragment in its own variable. Check the other render_doc callers in songjson.rs for the same mistake (any name built from user text or JSON) and fix those too.

The supervisor reruns CI after the push. The macOS jobs of that run were cancelled by GitHub runner trouble, not by the code, and are rerun with it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No test in crates/orb-cli/tests/songjson.rs builds a file name from JSON text or other characters Windows refuses
- [ ] #2 cargo test --workspace, clippy and nightly fmt pass; the supervisor confirms the CI Windows job after the push
<!-- AC:END -->
