---
id: TASK-354
title: 'Radio mode: keep switching songs in a background tab (Brave)'
status: To Do
assignee:
  - '@agent-complex'
created_date: '2026-12-01T16:17:00Z'
labels:
  - ui
  - player
milestone: m-6
dependencies: []
references:
  - crates/orb-ui/src/web.rs
  - crates/orb-player/src/lib.rs
  - docs/web.md
priority: high
type: bug
ordinal: 322700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user's report (2026-12-01, local Brave on desktop, radio mode on, the tab in the background): the web app switches a few songs, then playback stops until the tab is activated again.

Cause [G]:
- Radio mode's switch runs in the page's drawing loop (App::web_radio_frame, crates/orb-ui/src/web.rs). Since task-347 the player stops at the loop end, and the next song is opened and started only on the next drawn frame.
- A hidden tab gets no frames, and its timers are throttled. Chromium exempts a tab that is audible, judged by the measured output level: a context delivering zeros is not audible.
- While a song plays the tab is audible and frames keep coming, so the first switches work. At each switch the output goes silent (the stop, then the open, the load and the start). Once a silent gap, or a song's own silent tail, lasts long enough, the tab loses the audible state. It is then throttled or frozen, and the switch waits until the tab is shown.
- Before task-347 a background song just looped, so this didn't show.

What to do (the user's direction, 2026-12-01):
1. Measure first, in Brave through the Claude in Chrome extension (label it "Brave (via the extension)"):
   - radio mode in a hidden tab;
   - a log of when the page stops getting frames and timers, when the tab loses the audible state (if observable), and when each switch happens;
   - songs with silent tails of different lengths (a few seconds up to tens of seconds).

   Record the observed rules in docs/web.md.
2. The seamless switch in the audio thread (needed in any case, because the page can't be relied on to act while hidden):
   - while a song plays in radio mode, the prefetched next song and its mod are loaded into the player as a waiting song;
   - at the loop end the player starts the waiting song itself, with no stop and no gap;
   - the audio thread tells the page which song now plays (a worklet message), and the page catches up on its next frame: the document, the panel, the title, the address bar and the next prefetch;
   - if no song is waiting at the loop end (a slow download), the player stops as now and radio mode continues when the page runs again.

   This touches orb-player (a waiting song, the switch at the loop end, the snapshot or message) and crates/orb-ui/src/web.rs. With radio mode off, nothing changes. The desktop app and the plugin are untouched.
3. If the measurement shows silent tails still freeze the tab, compare these variants by the same measurement, and report them for the user to choose (a Decide task if not clear-cut):
   - (a) the real output played through an <audio> element (MediaStreamAudioDestinationNode as its source) with the Media Session API;
   - (b) a signal too quiet to hear (the lowest bit level) while radio mode is on in a hidden tab. It changes the output, so it is not bit-exact: it must be opt-in or limited to that case;
   - (c) a looping silent <audio> element, expected not to help, tested to confirm.

The user checks the result in Brave with the tab in the background for a long session (a review server on the LAN, as in task-347).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A measurement in Brave (via the extension) of a hidden radio-mode tab records when frames and timers stop and when the switches happen, with songs that end in silence; docs/web.md states the observed rules
- [ ] #2 In radio mode the player switches to the prefetched next song itself at the loop end, with no silent gap, and the page catches up on its next frame; a test of the player shows the switch is sample-continuous and that nothing changes with radio mode off
- [ ] #3 If silent tails still freeze the tab, variants (a) audio element with Media Session, (b) an inaudible signal, (c) a silent audio loop are measured and reported for the user's choice
- [ ] #4 The user checks a long background session in Brave and reports radio mode keeps switching
- [ ] #5 cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
<!-- AC:END -->
