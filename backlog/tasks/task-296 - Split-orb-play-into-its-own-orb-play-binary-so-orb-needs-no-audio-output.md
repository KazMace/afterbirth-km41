---
id: TASK-296
title: Split orb play into its own orb-play binary, so orb needs no audio output
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-24T18:02:00Z'
updated_date: '2026-11-30T11:46:00Z'
labels:
  - cli
  - player
  - tools
  - docs
dependencies: []
references:
  - crates/orb-cli/src/main.rs
  - crates/orb-cli/Cargo.toml
  - scripts/build.sh
  - scripts/package.sh
  - docs/building.md
  - README.md
priority: low
type: enhancement
ordinal: 269700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
**Why:** the user asked for this on 2026-11-24; it is unscheduled. Today the `orb` CLI (crate orb-cli) depends on orb-player for `orb play` (crates/orb-cli/src/main.rs around line 571, `orb_player::output::start`), so it links cpal and the platform's audio libraries. On Linux that means libasound. `orb render`, `compare`, `info` and `mod` need none of that: they should build and run on a machine with no audio output device or audio libraries, such as a server, a container or CI.

**What changes:**
- **A new binary `orb-play`**, in a new crate crates/orb-play, plays a song in the real-time player as `orb play` does today. It keeps the same arguments (the song, `--mod-dir` / `ORB_MOD_DIR`), the same start and exit lines, the same exit codes, and the default output with 2048 frames (task-191 left `orb play` unchanged). The shared argument and mod handling it needs comes from orb-cli as a library, or moves to wherever avoids duplication; orb-cli's lib must not pull in orb-player.
- **orb-cli no longer depends on orb-player or cpal**, directly or through another crate. Check with `cargo tree -p orb-cli -i cpal`, which must find nothing.
- **`orb play` stays as a subcommand and launches `orb-play`** (the user's change, 2026-11-30, replacing the earlier "print a message" plan). `orb play ARGS...` runs the `orb-play` executable from the same folder as the running `orb` (std::env::current_exe, symlinks resolved; `orb-play.exe` on Windows). It passes every argument through unchanged, with stdin, stdout and stderr inherited, and exits with orb-play's exit code. If orb-play is not there, orb prints an error naming the path it looked for (e.g. "orb play needs orb-play next to orb: /path/to/orb-play not found") and exits with a documented non-zero code. There is no PATH lookup, so a stray orb-play of another version is never run. `orb play --help` says it runs orb-play. Ctrl+C stops both: the child gets the signal from the terminal, and orb waits for it.
- **Packaging:** scripts/build.sh and scripts/package.sh build and ship `orb-play` next to `orb` on all six targets (orb-play.exe on Windows). Update the macOS app or DMG layout if it carries `orb`, the README.txt run lines and the release workflow if it names the binaries. docs/building.md gets the binary table and the Linux build-dependency note (orb builds without ALSA dev headers; orb-play and the app need them).
- **Docs:** every `orb play` mention in README.md, docs/building.md, docs/ui_spec.md, docs/plugin.md, docs/rbm.md and docs/midi.md (and the site if it mentions it) becomes `orb-play`. AGENTS.md's run line too, if it names `orb play`.
- **CI and the workflows** (the user's addition, 2026-11-30): install the audio libraries only where something that links cpal is built. Today libasound2-dev is installed in ci.yml (the test and clippy jobs and the plugin job), release.yml (the Linux package build, and the ui-art step, whose comment says "ui-art links the workspace's cpal") and pages.yml (the Install ALSA step, for `orb web-index`). After the split:
  - pages.yml builds only orb-cli, so it must not install ALSA;
  - a job that builds the whole workspace still needs it (orb-play, orb-ui, orb-plugin);
  - check each other job with `cargo tree -i cpal` for the packages it builds, and drop the install where nothing needs it; for ui-art, build it with `-p` so that the workspace's cpal is not linked if ui-art does not need it.
  Add a CI job (Linux, no libasound2-dev installed) that builds and tests orb-cli alone and runs `orb render` on a test song. That proves criterion 2.
- **Tests:** existing `orb play` tests move to orb-play. Tests cover `orb play` running orb-play from orb's folder with the arguments passed and the exit code returned (a stub orb-play in a temp folder next to a copied orb, or an injectable path), and the error and exit code when orb-play is missing.

**Not a compatibility concern:** `orb play` shipped in releases, which is why it is kept as a message rather than removed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new orb-play binary plays a song exactly as orb play did (arguments, lines, exit codes, default output, 2048 frames)
- [ ] #2 orb-cli has no orb-player or cpal dependency (cargo tree -p orb-cli -i cpal finds nothing); orb render works on a Linux box without ALSA libraries (checked in a container or CI job without libasound)
- [ ] #3 The packages of all six targets ship orb-play next to orb; README.txt, README.md and the docs name orb-play
- [ ] #4 cargo test --workspace, clippy -D warnings (macOS and Windows) and nightly fmt --check pass
- [ ] #5 orb play runs orb-play from orb's own folder, passing the arguments and returning its exit code; without orb-play it prints the path it looked for and exits with a documented non-zero code; tests cover both
- [ ] #6 No workflow installs libasound2-dev for a job that builds nothing linking cpal (pages.yml has no ALSA step); a Linux CI job without libasound2-dev builds and tests orb-cli and runs orb render
<!-- AC:END -->
