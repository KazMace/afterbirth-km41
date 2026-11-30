---
id: TASK-342
title: 'orb help: Windows usage line says orb.exe, so orb help differs from orb --help'
status: To Do
assignee:
  - '@agent-chore'
created_date: '2026-11-30T13:04:00Z'
labels:
  - cli
milestone: m-5
dependencies: []
references:
  - crates/orb-cli/src/main.rs
  - crates/orb-cli/tests/songjson.rs
priority: high
type: bug
ordinal: 311700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: CI run 46420933756 (main at 3ae4fac, 2026-11-30) fails on windows-latest only, in crates/orb-cli/tests/songjson.rs orb_help_prints_the_commands_and_the_guide. `orb help` (task-319, crates/orb-cli/src/main.rs fn help) parses `["orb", ..., "--help"]` in-process, so its usage line says "Usage: orb <COMMAND>". But `orb.exe --help` run directly takes clap's bin name from argv[0], "orb.exe", so its usage says "Usage: orb.exe <COMMAND>", and the test's equality fails.

Fix: set `bin_name = "orb"` in the #[command(...)] of `Cli` (main.rs about line 27), so every help and usage line says "orb" on all platforms, both ways. If orb-play's clap command has the same issue, set `bin_name = "orb-play"` there too. Check that no other test relies on "orb.exe" in the usage line.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Cli has bin_name = "orb" (and orb-play bin_name = "orb-play" if it uses clap's usage line), so the usage says orb on Windows too
- [ ] #2 cargo test --workspace, clippy and nightly fmt pass; the Windows CI job passes after the push (the supervisor checks)
<!-- AC:END -->
