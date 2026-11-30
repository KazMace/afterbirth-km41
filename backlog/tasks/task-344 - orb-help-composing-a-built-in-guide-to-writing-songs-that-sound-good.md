---
id: TASK-344
title: 'orb help composing: a built-in guide to writing songs that sound good'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-11-30T14:10:00Z'
updated_date: '2026-11-30T14:14:00Z'
labels:
  - cli
  - docs
milestone: m-5
dependencies: []
references:
  - crates/orb-cli/src/main.rs
  - docs/song_json.md
priority: medium
type: docs
ordinal: 313700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: pull request 6 on GitHub (by gaolivaresm, from the fork gaolivaresm/openrb-338, head e50fc7e87a6dda448eccf6396fb7dc3b8b8a0e23) adds an MCP server and docs/beats.md, a 616-line cookbook for writing songs that sound good, learned from writing eleven songs. The MCP server is not wanted: since task-319, an agent with a shell does the same with `orb to-json`, `orb from-json`, `orb info` and `orb render`. The cookbook is worth keeping. The user decided on 2026-11-30 to turn it into a second built-in guide, `orb help composing`.

Source: read the PR's docs/beats.md with
  gh api "repos/pingw33n/OpenRB-338/contents/docs/beats.md?ref=e50fc7e87a6dda448eccf6396fb7dc3b8b8a0e23" --jq .content | base64 -d
(read-only; nothing in the PR is merged). It is written against tools/rbs.py's spec format and the MCP tools, which this guide does not use.

The user's requirements (2026-11-30):
- Written for the current tooling, and read from an INSTALLED app: `orb` on PATH (or the app's bundled orb). No repository paths, no `target/release/orb`, no `cargo`, no tools/*.py, no MCP, no task ids or file references. It is user-facing and self-contained, like `orb help song-json` (same style, plain text under 100 columns, built in with include_str!, covered by the same self-containment test).
- It does NOT repeat `orb help song-json`: it refers to that guide for the format (fields, tokens, positions) and adds only the musical craft: how to make a song that sounds good and how to check it.
- Examples are in the song JSON format (partial documents merged with --merge-onto where that helps) and are tested: each example converts with `orb from-json` and renders.

What to keep from the cookbook, each claim checked against the engine, docs/ and the shipped songs (drop or correct anything that doesn't hold, and list what was dropped in the notes):
- the traps: in song mode, a setting given only in "devices" and never in a track event (verify which settings the song track overrides and which carry over); a level of 0 at the start silences a device for the whole song; the open and closed hi-hat exclusion; accent is not a sound of its own; shuffle (the guide already defines it: link, don't repeat);
- making a song rather than a loop: arrangement, pattern changes per bar, mutes, the delay as an instrument, filter sweeps with track events, the levels that work;
- the musical vocabulary the shipped songs use (e.g. the bass intervals), with the counts re-derived from the corpus or the shipped songs, not copied;
- the tricks: 32-step lines from two 16-step patterns, 3/4 time, tuned toms, a held note with a rhythm, micro-variation;
- checking the result: orb info, orb render, and listening or measuring (e.g. that a knob moved, that the song is not silent), using only orb's commands.
Nothing is copied from the 1998 manual or the magazine article the cookbook cites; the text is new.

Credit: a short line at the end crediting the cookbook's author ("Based on a cookbook by gaolivaresm") — the user confirms the wording at review.

`orb help` lists the new guide, and an unknown topic's error names both guides. Update docs/song_json.md's pointer if it should name the composing guide.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 orb help composing prints a self-contained, user-facing guide (no repository paths, cargo, scripts, MCP or task ids; lines under 100 columns), covered by the self-containment test; orb help lists it
- [ ] #2 It refers to orb help song-json for the format and does not repeat it
- [ ] #3 Every claim kept from the cookbook is checked against the engine, docs/ or the shipped songs, with the evidence in the notes and the dropped or corrected claims listed
- [ ] #4 Every example converts with orb from-json and renders (a test)
- [ ] #5 The user reviewed the guide, including the credit line; cargo test --workspace, clippy and nightly fmt pass
- [ ] #6 The cookbook's format traps are added to orb help song-json next to the fields they concern (each checked), and orb help composing holds only the craft
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-11-30, the user's split: the cookbook's traps, which are facts about what the format means (e.g. a device setting with no track event in song mode, a level of 0 at the start, the open and closed hi-hat exclusion, accent is not a sound), go into orb help song-json (docs/song_json.md), next to the fields they concern. orb help composing holds only the craft (arrangement, the vocabulary of the shipped songs, the tricks, checking by ear) and starts by pointing to orb help song-json. Criterion 2 reads accordingly: composing does not repeat song-json, and the traps live in song-json.
<!-- SECTION:NOTES:END -->
