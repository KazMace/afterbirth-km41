---
id: TASK-333
title: >-
  Pages: the web app's version is the tag's only at the tag's commit, else the
  build time
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-30T08:40:00Z'
labels:
  - tools
  - docs
milestone: m-6
dependencies: []
references:
  - .github/workflows/pages.yml
  - scripts/release-env.sh
  - docs/building.md
priority: medium
type: enhancement
ordinal: 304700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the web app on Pages shows the latest release's version with the deployed commit, e.g. "2026.1126.0917 (3cfba22)" on 2026-11-30, though main had moved well past that release. The pages workflow always builds with the tag's time (.github/workflows/pages.yml, "Build environment of the web app": `scripts/release-env.sh "$TAG"`). A by-hand Pages run builds the current main, so the version is misleading. The user's rule (2026-11-30): if there are no changes since the latest release tag, use the tag's version; otherwise use the current timestamp.

Context:
- pages.yml picks the tag in the "Choose the release" step: the event's tag, the `tag` input, or the latest release.
- scripts/release-env.sh prints SOURCE_DATE_EPOCH (from the tag via scripts/version.sh --epoch TAG, or now without an argument) and ORB_BUILD_BRANCH. crates/orb-ui/build.rs makes the version string YYYY.MMDD.HHMM from SOURCE_DATE_EPOCH.
- The download links and the landing page keep using the tag; only the web app's build time changes.

What to do:
- "No changes" means the checked-out HEAD is the tag's commit (`git rev-parse HEAD` equals `git rev-parse "$TAG^{commit}"`). Then call `release-env.sh "$TAG"`, as now. Otherwise call it with no argument, giving the build time (now, UTC). The checkout has fetch-depth 0, so the tag resolves.
- Log which case applied ("version of TAG" or "build time, HEAD is N commits past TAG").
- Docs: the pages.yml header comment, and docs/building.md "The web page", plus docs/web.md if it states the version rule.
- Only the Pages run can test this; no local test is needed beyond running the shell logic in a scratch clone against a tag and a later commit. Record the commands and the output.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 pages.yml gives the web app the tag's version when HEAD is the tag's commit, and the build time (UTC) otherwise; the run log says which, and why
- [ ] #2 The logic is checked in a scratch clone for both cases (HEAD at the tag, HEAD past it), with the commands and the output in the notes
- [ ] #3 The pages.yml comments and docs/building.md (and docs/web.md if it covers the version) state the rule
<!-- AC:END -->
