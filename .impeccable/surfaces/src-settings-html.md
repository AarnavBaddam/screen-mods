---
version: 1
slug: "src-settings-html"
primary_target: "src/settings.html"
related_targets: ["src/settings.js"]
---

## Scope

Settings window of Screen Mods (Tauri desktop app). Mode: Operate. Audience: the author first, then friends/devs it is shared with. Task: choose screen, position (taskbar right/left, top notch pill), edge distance, which widgets show in bar/panel and their order, which launch buttons appear, start with OS; see whether each data source (Claude, Codex, gh) is connected. Opened occasionally; changes apply live.

## Direction contract

THESIS: Every setting in one grouped, searchable column under a pinned live preview of the real bar; refuses the Windows-Settings sidebar-of-pages and the first-run wizard.

OWN-WORLD: The panel's world, opaque: near-black ground #111113, raised rows #1c1c1f, hairline dividers #232327, orange #f08c3c for active controls and focus, GitHub greens for connected/OK, amber for needs-attention. Segoe UI Variable, 13px rows, 11px uppercase group labels. No translucency anywhere.

STORY: The visitor sees exactly what their bar looks like right now, finds any setting by typing, flips it, and watches the preview change; a friend sees in each widget row whether its tool is connected and what to do if not.

FIRST VIEWPORT: Top: search field (full width) with the window title left of it. Under it a pinned preview tile drawn like the user's screen edge showing the actual strip or notch pill with live values. Then grouped rows: Placement (Screen select, Position segmented control, Distance slider), Widgets (toggle, Bar checkbox, reorder, connection status), Launchers (toggles), General (Start with OS).

FORM: Dense searchable list, 7th of 7 on the ordered list. seed:3ca922f281963c7b

Signature interaction: the pinned preview re-renders from real widget data as settings change, and search dims non-matching rows and collapses empty groups.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
