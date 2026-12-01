---
id: TASK-349
title: 'orb levels: measure a song''s levels per bar, section and machine'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-01T11:01:00Z'
labels:
  - cli
  - docs
milestone: m-6
dependencies:
  - TASK-344
references:
  - crates/orb-cli/src/main.rs
  - docs/composing.md
priority: medium
type: feature
ordinal: 318700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: five test runs (2026-12-01) of agents composing songs from `orb help composing` (task-344) showed that agents cannot listen, so they measure renders. The guide gives a standard-library Python script, levels.py (per bar: peak, RMS, brightness, "silent"/"CLIPS" marks, optional per-16th RMS). Each agent still wrote its own scripts for:
- per-section summaries over bar ranges;
- solo renders of one machine (a merge document turning the other channels' switches off, then from-json and render per channel);
- reading FLAC as well as WAV.

The last agent asked for `orb render --solo 303-1` and a built-in levels command.

Goal: a public orb command that measures a song or a render, so the guide can replace levels.py and the solo recipe with one command. A shape to start from (the agent may refine it, and must keep it simple):
- `orb levels SONG.rbs|RENDER.wav [--range A:B] [--steps] [--solo 303-1|303-2|808|909] [--sections 1:8,9:24,...] [--json]`.
- Given a song, it renders internally, as orb render does, with the same options for mods. --solo renders with the other channels off.
- Per bar it prints the peak and RMS in dBFS, the brightness as levels.py defines it, and the silent/CLIPS marks (silent below -60 dBFS; each bar's window starts 64 frames early, as levels.py does). --steps adds the RMS per 16th. --sections prints one summary line per range. Bars are numbered as song positions counted from 1, matching task-348.
- --json gives machine-readable output.

When done, update `orb help composing` section 10 to use it, keeping a note that any audio tool also works, and replace the levels.py tests with tests of the command.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 orb levels measures a song (rendering it) or a WAV/FLAC render, per bar: peak, RMS, brightness, silent and CLIPS marks, as orb help composing's levels.py does; bars numbered as song positions from 1
- [ ] #2 --steps, --range, --solo (one machine, the other channels off) and --sections (summaries over bar ranges) work; --json gives the same data machine-readably
- [ ] #3 orb help composing section 10 uses orb levels instead of levels.py and the solo merge recipe; its tests use the command
- [ ] #4 orb levels --help documents it; cargo test --workspace, clippy and nightly fmt pass
<!-- AC:END -->
