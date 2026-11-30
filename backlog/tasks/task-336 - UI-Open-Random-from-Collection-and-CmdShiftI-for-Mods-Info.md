---
id: TASK-336
title: >-
  UI: Open Random from Collection, Cmd+Shift+I for Mods > Info, the app icon on
  the site's Open button
status: To Do
assignee:
  - '@agent-worker'
created_date: '2026-11-30T11:53:00Z'
updated_date: '2026-11-30T12:09:00Z'
labels:
  - ui
  - docs
  - tools
milestone: m-5
dependencies: []
references:
  - crates/orb-ui/src/shortcuts.rs
  - crates/orb-ui/src/menu.rs
  - crates/orb-ui/src/key_help.rs
  - docs/ui_spec.md
  - docs/web.md
priority: medium
type: enhancement
ordinal: 307700
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: the user asked for two small menu changes on 2026-11-30.
1. Rename the web page's File menu item "Open from Collection (Random)" to "Open Random from Collection". Its shortcut stays Cmd/Ctrl+Shift+Y (shortcuts.rs OPEN_RANDOM).
2. Give Mods > Info the shortcut Cmd+Shift+I (Ctrl+Shift+I off macOS), defined in crates/orb-ui/src/shortcuts.rs like the others, so the menu shows it and key_help lists it.

3. Site (the user's addition, 2026-11-30): the landing page's web app "Open" button (site/index.html, section id="web", the <a class="button" id="web-link">) shows the app's icon next to its text. Use the icon the web app itself uses: site/img/icon.svg or favicon.svg, whichever is the app's icon (crates/orb-web/index.html takes favicon.svg). Size it to the button's text height and keep it legible on the button's background. The download buttons are a style reference if they carry icons. Check light and dark if the site has both, and phone width. The user reviews the site before merge (tools/build_site.py builds it locally; serve the built folder).

Context and pitfalls:
- The label appears in crates/orb-ui/src/menu.rs, web.rs, key_help.rs (the Keys help), shortcuts.rs comments, the tests (crates/orb-ui/tests/menu.rs), docs/ui_spec.md, docs/web.md, and possibly site/ or README.md. Change every user-visible mention; comments may keep task references.
- File > Info is Cmd+I (shortcuts::INFO). egui's shortcut matching may let Cmd+Shift+I also match Cmd+I, depending on how `consume_shortcut` treats an extra Shift. Make sure Cmd+Shift+I opens only Mods > Info and Cmd+I only File > Info (consume the Shift one first, or match exactly), and test both.
- The plugin's editor shares the menu: check that the shortcut works there or is consistently absent, as the other shortcuts are.
- Web: on Windows and Linux, Ctrl+Shift+I opens the browser's developer tools, and a page cannot stop it. Note this in docs/web.md's shortcut section and the Keys help, as was done for the other browser-reserved keys (docs/web.md 9.4). Don't pick another key unless the user asks.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The web File menu, the Keys help and the docs say "Open Random from Collection"; no user-visible "Open from Collection (Random)" remains
- [ ] #2 Cmd+Shift+I (Ctrl+Shift+I) opens Mods > Info and the menu shows it; Cmd+I still opens File > Info only; tests cover both
- [ ] #3 docs/ui_spec.md and docs/web.md list the shortcut (with the browser's developer-tools note); cargo test --workspace, clippy (native and wasm32 orb-web) and nightly fmt pass
- [ ] #4 On the landing page the web app's Open button shows the app's icon beside its text (desktop and phone width), and tools/build_site_test.py passes; the user reviewed the site
<!-- AC:END -->
