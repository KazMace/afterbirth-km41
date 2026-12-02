---
id: TASK-355
title: 'Radio mode: a Save in the frame of a switch takes the started song''s tracks'
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-12-02T08:09:00Z'
labels:
  - ui
milestone: m-6
dependencies: []
references:
  - crates/orb-ui/src/link.rs
  - crates/orb-ui/src/menu.rs
  - crates/orb-ui/src/web.rs
priority: low
type: bug
ordinal: 323700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the final review of task-354 (2026-12-02) found a narrow residual. In radio mode the player starts the waiting song itself at the loop end (Snapshot.next_started, next_generation). The page refuses the started song when another document was opened or the open song was edited (App::web_radio_started, Link::refuse_next), and refresh_tracks then skips the refused generation.

But refresh_tracks is also called from song_for_save (crates/orb-ui/src/menu.rs, File > Save). If a Save runs before web_radio_frame in the frame where the switch first arrives, its first snapshot poll can take the started song's tracks into link.loaded before refuse_next runs, and the saved song gets the started song's tracks under the edited panel. It needs a Save in the one frame right after a switch, so it is very rare.

What to do: make Link::refresh_tracks (crates/orb-ui/src/link.rs) skip snapshot.next_generation while next_started names a song the page has not yet adopted or refused, or poll the radio switch before any menu action in the frame. Add a native test in crates/orb-ui/tests/radio_next.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Save (song_for_save) in the frame where the player's started song first arrives keeps the open song's tracks; a native test in crates/orb-ui/tests/radio_next.rs shows it
- [ ] #2 cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
<!-- AC:END -->
