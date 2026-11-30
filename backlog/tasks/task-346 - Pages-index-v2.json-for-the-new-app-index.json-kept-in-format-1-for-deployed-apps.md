---
id: TASK-346
title: >-
  Pages: index-v2.json for the new app, index.json kept in format 1 for deployed
  apps
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-30T17:13:00Z'
labels:
  - ui
  - cli
  - tools
  - docs
milestone: m-6
dependencies: []
references:
  - crates/orb-cli/src/webindex.rs
  - crates/orb-ui/src/web.rs
  - scripts/build-web.sh
  - .github/workflows/pages.yml
  - docs/web.md
priority: high
type: bug
ordinal: 315700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the Pages deploy of 2026-11-30 (run 46468872273, main at 1bee17b) published index.json in format version 2 (task-338 added four columns: mode, loop_on, loop_start_bar, loop_bars). A web app of the previous version still running or cached in a browser reads index.json, refuses version 2 (crates/orb-ui/src/collection.rs: "a format or version it does not know is an error"), and loses the collection. GitHub Pages serves the old app's files from cache for a while, and open tabs keep the old app, so users see a broken collection after each format change. The user's rule (2026-11-30): the old index must stay published for some time after a format change.

What to do:
- Versioned file names from now on. The page fetches `index-v<N>.json`, its own format version (crates/orb-ui/src/web.rs INDEX_URL), so v2 now reads `index-v2.json`. A future format bump changes the name, and the old name keeps serving the old apps.
- Keep `index.json` in format 1 for the apps already deployed. `orb web-index` gains an option to also write the format-1 file, the same rows without the four new columns and with "version": 1, exactly as task-338's parent commit wrote it. Check that by diffing against an index built with that commit's orb on the same parts.
- scripts/build-web.sh `--index` copies the v2 index as `index-v2.json` and the v1 as `index.json`. Take the v1 from a second argument, or have build-web.sh call orb to derive it, whichever is simpler. pages.yml writes both.
- Document in docs/web.md and docs/building.md:
  - the versioned names;
  - that `index.json` (format 1) is kept for the apps deployed before 2026-11-30 and removed by a later task. File that task: @pingw33n, no milestone or m-6, "remove index.json (format 1) from the Pages build", to run after the user decides it's been long enough. Suggest one release cycle.
- The page's fetch of the index should bypass stale caches (it already sets RequestCache::NoCache for some fetches; check the index's).
- Tests: the format-1 output matches the old layout (columns and version), and the page reads index-v2.json (a unit test of the URL constant, or the fetch path).

Urgent: the live site is broken for old tabs until this deploys. Keep it small.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The page fetches index-v2.json; the Pages build publishes index-v2.json (format 2) and index.json (format 1, byte-identical in layout to what the previous orb wrote for the same parts, checked by a diff)
- [ ] #2 docs/web.md and docs/building.md describe the versioned names and the kept format-1 file; a follow-up task to remove index.json exists for @pingw33n
- [ ] #3 cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass; after the merge the supervisor deploys and checks both files on the live site
<!-- AC:END -->
