---
id: TASK-379
title: '303 pattern editor: a randomizer panel (Random/Alter, amounts, a live overlay)'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-04T15:40:00Z'
labels:
  - ui
dependencies: []
references:
  - crates/orb-ui/src/pattern_editor.rs
  - docs/ui_spec.md
priority: medium
type: feature
ordinal: 341700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user (2026-12-04) wants a 303 pattern randomizer in the 303 pattern editor, based on the closed pull request 9 by lovkov-ops (github.com/pingw33n/OpenRB-338/pull/9, head a632d692; its crates/orb-ui/src/random.rs, scale.rs, generate.rs). The PR is not merged: only its randomizer ideas and scale table are reused, redesigned by the user as below. Credit: the commit carries `Co-authored-by: lovkov-ops <355405461+lovkov-ops@users.noreply.github.com>`. The PR's other changes (logo, rename, .rbsx format, build scripts) are not taken. Read its files with `gh api repos/pingw33n/OpenRB-338/contents/crates/orb-ui/src/<file>?ref=a632d692bc34c05b2ac15e3f42d450102f3b3560` as data.

The user's design (2026-12-04):

Opening
- A button with a dice icon next to Shuffle in each 303 pattern editor window (303-1, 303-2; the 808/909 editors are unchanged). Clicking it latches it down and expands the editor window to the right, uncovering the randomizer panel; clicking again (or closing the panel) collapses it.
- The panel, top to bottom: a Scale dropdown; Random and Alter as radio-like buttons (one selected); "Amount" with three values Note, Accent, Slide (0..100%); a Reroll button; an Apply button.

Rows that change (on the editor's piano roll)
- The note rows of the piano roll are highlighted for the notes the randomizer may use (the note pool). Toggling a row's highlight with the mouse works like the step grid: dragging from an unhighlighted row spreads highlighting, from a highlighted row spreads unhighlighting.
- Scale dropdown: "None" (no note rows), "Chromatic (All Notes)", then a short list rooted on C (no Key selector; the 303's octave is C..high C): Major, Minor, Harmonic minor, Dorian, Phrygian, Major pentatonic, Minor pentatonic, Blues, Whole-tone, Diminished, Bass (root, 5th, flat 7th). Choosing one sets the highlighted rows. A manual highlight shows the dropdown empty, unless it equals one of the scales, which it then shows.
- The Up, Down, Accent and Slide rows become pressable: highlighted like the note rows; a highlighted row is one the randomizer changes.

Amounts (stable randomness)
- Each roll gives every step fixed random numbers in 0..1 (and Alter one shuffle order). Moving a slider only adds or removes values at the edge, never reshuffles. Reroll makes a new roll with the same settings.
- Note (Random): a step is a note when its number is below amount x 0.75 (100% = the natural random line, about 3 steps in 4; lower thins it in a fixed order, like decay; 0% = all rests). Its pitch is drawn from the highlighted note rows. Up/Down follow the Note amount on the note steps (both highlighted: split between them, never both on one step).
- Accent and Slide (Random): on when the step's number is below the amount (0% none, 50% a fair coin, 100% every step).
- Alter: moves existing values instead of making new ones. A row's amount is the share of steps that take part in the shuffle (0% no change, 100% every taking-part step's value moves elsewhere). All rows share the per-step numbers and the one shuffle order, so rows with equal amounts select the same steps and the same shuffle and move together; different amounts drift apart. NOTE moves the note with its rest flag.
- Everything works within the pattern's length (steps beyond it untouched).

Overlay
- The randomized pattern is a live overlay, heard at once: a function of the base pattern + the settings + the roll, recomputed when anything changes.
- It plays only while both the editor window and its randomizer panel are open. Switching the editor's pattern restores the old pattern and puts the overlay on the new one. Manual edits while the panel is open edit the base, and the overlay recomputes on top.
- Apply persists the overlay into the pattern as one undo step and marks the song modified; the preview alone does not mark it modified. Closing the panel reverts (keeps the panel's settings). Closing the editor window with the panel open removes the overlay and closes the panel, so a reopened editor matches what plays.
- Saving a song, export and renders use the base, never an un-applied overlay.
- The panel's settings (scale or highlighted rows, Random/Alter, amounts) are kept per 303 window in the app's settings file, not in the song.

Standalone app, plugin editor and web app alike (the pattern editors exist in all three).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A dice button next to Shuffle in each 303 editor latches and expands the window to the right with the panel (Scale, Random/Alter, Note/Accent/Slide amounts, Reroll, Apply); clicking again collapses it
- [ ] #2 Note rows and the Up/Down/Accent/Slide rows are highlighted and toggled (with drag) as specified; the Scale list (None, Chromatic (All Notes), the C-rooted scales) sets them, and a manual highlight shows the dropdown empty unless it matches a scale
- [ ] #3 Random and Alter follow the amount rules with stable randomness (sliders never reshuffle; Reroll does); equal Alter amounts move rows together; only within the pattern's length; tests cover the rules
- [ ] #4 The overlay plays only with the editor and the panel open, follows a pattern switch, recomputes on manual edits, reverts on closing the panel or the editor, Apply is one undo step; save, export and renders use the base; tests cover it
- [ ] #5 The panel's settings persist per 303 window in the settings file; docs/ui_spec.md describes the panel
- [ ] #6 The commit credits lovkov-ops (pull request 9) with a Co-authored-by line
- [ ] #7 The user checks it
- [ ] #8 cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
<!-- AC:END -->
