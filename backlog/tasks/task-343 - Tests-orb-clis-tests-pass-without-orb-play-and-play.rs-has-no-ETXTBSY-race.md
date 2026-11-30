---
id: TASK-343
title: 'Tests: orb-cli''s tests pass without orb-play, and play.rs has no ETXTBSY race'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-30T13:38:00Z'
labels:
  - tests
  - cli
milestone: m-5
dependencies: []
references:
  - crates/orb-cli/tests/mods.rs
  - crates/orb-cli/tests/play.rs
  - .github/workflows/ci.yml
priority: high
type: bug
ordinal: 312700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: CI run 46427784561 (main at 5370b8a, 2026-11-30, the first with task-296) fails in two Linux jobs. Both failures are tests task-296 added or changed; neither is a product bug.

1. Job "orb without audio libraries" (`cargo test -p orb-cli` only), crates/orb-cli/tests/mods.rs:348, a_mod_that_is_not_recrypted_is_an_error_naming_orb_recrypt. The test checks that `orb play SONG --rb20ful DAT` exits 2 (an unknown option). But `orb play` now passes every argument to orb-play. When only orb-cli is built there is no orb-play next to orb, so it exits 3. In the workspace job orb-play is built, and the run passed there. The test assumes something about orb-play's parse that orb-cli no longer owns.
   Fix: drop "play" from that loop in mods.rs. If coverage is wanted, check `--rb20ful` refusal in orb-play's own tests (crates/orb-play/tests/args.rs: orb-play rejects --rb20ful with exit 2). orb-cli's tests must pass without orb-play built.
2. Job "clippy and test (ubuntu-latest)", crates/orb-cli/tests/play.rs:117, help_says_it_runs_orb_play: `Text file busy` (ETXTBSY, os error 26) when running the copied orb. This is the Linux race where one test thread copies an executable (std::fs::copy holds a write fd) while another thread forks a child that inherits that fd, so exec of the fresh copy fails. The tests in play.rs copy orb and the stub into temp folders in parallel.
   Fix: make the copy-then-exec race-free. Either serialize the copy and spawn in play.rs with a shared Mutex (a static), or retry the spawn on ErrorKind::ExecutableFileBusy a few times with a short sleep, or both. Apply it to every test in play.rs that copies an executable, and to orb-play's tests if they copy too. The stub build (rustc into a temp folder) is part of the same race.

Check: run `cargo test -p orb-cli` with orb-play NOT built (e.g. `cargo clean -p orb-play` and confirm no target/debug/orb-play) and it passes. Run play.rs many times (e.g. a loop of 50 runs of `cargo test -p orb-cli --test play`) on this Mac; ETXTBSY is Linux-only, so a Linux run is best: use Docker if it's running, otherwise rely on CI after the push and say so.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 cargo test -p orb-cli passes with no orb-play built (mods.rs no longer runs orb play; any --rb20ful coverage for play is in orb-play's tests)
- [ ] #2 play.rs copies and runs executables without the ETXTBSY race (serialized or retried), checked by repeated runs, in Linux Docker if available
- [ ] #3 cargo test --workspace, clippy and nightly fmt pass
<!-- AC:END -->
