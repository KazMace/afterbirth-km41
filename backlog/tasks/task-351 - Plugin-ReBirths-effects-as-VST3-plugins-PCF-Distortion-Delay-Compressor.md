---
id: TASK-351
title: 'Plugin: ReBirth''s effects as VST3 plugins (PCF, Distortion, Delay, Compressor)'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-01T11:45:00Z'
updated_date: '2026-12-02T08:17:00Z'
labels:
  - player
  - ui
  - docs
dependencies: []
references:
  - crates/orb-plugin/src/lib.rs
  - docs/plugin.md
priority: low
type: feature
ordinal: 319700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user (2026-12-01) wants ReBirth's effects usable on their own in a DAW, so a user can put other effects in the middle of ReBirth's chain. For example: the instrument's 303-1 output (its inserts off in the instrument), then a DAW EQ, then OpenRB-338 PCF, then OpenRB-338 Delay. A Reddit comment asked for per-machine outputs with the effects kept. The outputs already exist (task-256, task-300, docs/plugin.md 13), but taking a channel out of the Mix loses the shared delay and the master compressor.

Not scheduled: the user asked to file this without planning it in a milestone.

What (the user's design, 2026-12-01):
- Four VST3 effect plugins: OpenRB-338 PCF, OpenRB-338 Distortion, OpenRB-338 Delay, OpenRB-338 Compressor.
- They ship in the same OpenRB-338.vst3 bundle as the instrument: nice-plug's nice_export_vst3! takes several plugin types (nice-plug 0.4.2 src/wrapper/vst3.rs:67). One build, one install.
- Each needs its own unique class id and its own parameter ids. Once released, these follow the plugin-state rule: released states and parameter ids must keep loading.
- The effects' DSP is the engine's own (orb-engine), run at 44.1 kHz through the plugin's existing resampler at other host rates.
- Stereo handling:
  - PCF, Distortion and Compressor: apply separately on each side (two independent copies, one per side). On a mono input (L = R, as the instrument's per-device outputs carry) each side equals ReBirth's mono effect.
  - Delay: mix to mono for the delay, as ReBirth's send bus is mono. The dry stereo input passes through unchanged; the mono mix of the input, scaled by a send control, feeds the delay; the echoes are panned by the delay's pan and added to the output. Decide the mono mix ((L+R)/2 or L+R) so that a mono input reproduces ReBirth's send.
- Host sync: the PCF's 55 rhythms and the delay's time in steps follow the host's tempo and position, as the instrument's host sync does (docs/plugin.md).
- Editor: each plugin shows its own panel, the effect's section of the ReBirth panel (orb-ui-art), with a menu bar holding Help > About (the instrument's About content, naming the effect plugin).
- Docs (docs/plugin.md and the user-facing plugin docs): how to rebuild ReBirth's chain with them, so it sounds the same.
  - The inserts' order on a channel is distortion, PCF, compressor.
  - Pan the dry signal before the Delay, since in ReBirth the echoes follow the delay's pan, not the channel's.
  - Put the Compressor on the DAW's master bus to stand in for ReBirth's master compressor.
  - Known, inaudible differences: the level and pan curves are the DAW's; the PCF's 64-frame block clock may be offset by up to 63 frames from the instrument's; the parameter-change timing; resampling at other rates.

Context from the 2026-12-01 discussion: VST effects with several independent ins and outs in one instance are rare and poorly supported by DAWs (Ableton gives an effect only its main input and a sidechain), so it's one effect per plugin and the DAW's chain orders them.

A REAPER comparison (the user's addition, 2026-12-01):
- Test songs: one or more short .rbs songs, committed as test inputs, that exercise the effects and the mixer:
  - the distortion, the PCF and the compressor on different channels, including the master compressor;
  - the delay with sends from several channels and a delay pan different from the channel pans;
  - channel levels and pans, the master level;
  - song-track changes of these during the song.
- A new script in tools/ converts such a song into a REAPER project that rebuilds ReBirth's mixer in the DAW:
  - The instrument (the OpenRB-338 VSTi) plays the song, with every insert and the delay off inside it and every channel taken out of the Mix (Options > Output Routing).
  - Its four per-device outputs (303-1, 303-2, 808, 909) go to four tracks.
  - On those tracks, the effect plugins sit in ReBirth's order, with the song's settings and its song-track changes as REAPER automation. The channel level and pan go on the DAW faders and pans, the delay is fed after a pan as the docs say, and the master compressor and level go on the master track.
  - Document what the script can't reproduce, if anything.
- A REAPER test in the style of the existing opt-in one (ORB_REAPER, docs/plugin.md 7.1): it renders the generated project headless and compares it with orb render of the same song, reporting the difference (peak and RMS of the difference, per bar). It skips when ORB_REAPER is not set. Its pass threshold is set from the measured result and recorded in the task.
- The user's listening check: the user opens the generated projects in REAPER, plays them against the .rbs played directly, and reports any audible difference. The task is Done only after that check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OpenRB-338 PCF, OpenRB-338 Distortion, OpenRB-338 Delay and OpenRB-338 Compressor load in a DAW from the same OpenRB-338.vst3 bundle as the instrument, each with its own class id and parameters, and pass the plugin validators in CI
- [ ] #2 PCF, Distortion and Compressor process each side separately; on a mono input (L = R) each side matches the engine's effect sample for sample (test)
- [ ] #3 The Delay passes the dry stereo input unchanged and adds the echoes of a mono mix of its input, panned by the delay's pan; on a mono input it matches the engine's delay return (test)
- [ ] #4 The PCF and the Delay follow the host's tempo and position
- [ ] #5 Each plugin's editor shows its effect's panel section with a menu bar whose Help menu has About
- [ ] #6 docs/plugin.md and the user-facing plugin docs describe the plugins and how to rebuild ReBirth's chain with them
- [ ] #7 cargo test --workspace, clippy and nightly fmt pass
- [ ] #8 Test .rbs songs exercising the distortion, PCF, compressors, delay (several sends, its own pan), levels, pans and song-track changes are committed; a tools/ script turns a song into a REAPER project with the instrument's four per-device outputs (inserts and delay off inside it) routed through the effect plugins, faders, pans and master as the docs describe
- [ ] #9 An opt-in REAPER test (skips without ORB_REAPER) renders the generated projects and compares them with orb render, per bar, within a threshold recorded in the task
- [ ] #10 The user listens to the generated projects in REAPER against the .rbs songs played directly and reports no audible difference (the supervisor records the user's verdict)
<!-- AC:END -->
