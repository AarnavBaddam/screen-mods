---
name: Screen Mods
description: An opaque near-black island on the screen edge that shows developer signals at a glance and opens into a dense panel.
colors:
  ground: "#111113"
  raised: "#1b1b1e"
  raised-2: "#242428"
  line: "#2a2a2f"
  fg: "#f4f4f5"
  fg-dim: "#a8a8b3"
  fg-faint: "#8e8e99"
  accent: "#f08c3c"
  accent-ink: "#1a1006"
  ok: "#56d364"
  warn: "#fbbf24"
  bad: "#f87171"
  notch-grey: "#55555e"
  gh-0: "#151b23"
  gh-1: "#033a16"
  gh-2: "#196c2e"
  gh-3: "#2ea043"
  gh-4: "#56d364"
typography:
  headline:
    fontFamily: "Segoe UI Variable Text, Segoe UI, -apple-system, BlinkMacSystemFont, Inter, Cantarell, Ubuntu, system-ui, sans-serif"
    fontSize: "17px"
    fontWeight: 600
    letterSpacing: "-0.01em"
  title:
    fontFamily: "Segoe UI Variable Text, Segoe UI, -apple-system, BlinkMacSystemFont, Inter, Cantarell, Ubuntu, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 600
    lineHeight: 1.4
  body:
    fontFamily: "Segoe UI Variable Text, Segoe UI, -apple-system, BlinkMacSystemFont, Inter, Cantarell, Ubuntu, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.4
    fontFeature: "tnum"
  caption:
    fontFamily: "Segoe UI Variable Text, Segoe UI, -apple-system, BlinkMacSystemFont, Inter, Cantarell, Ubuntu, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
  label:
    fontFamily: "Segoe UI Variable Text, Segoe UI, -apple-system, BlinkMacSystemFont, Inter, Cantarell, Ubuntu, system-ui, sans-serif"
    fontSize: "11px"
    fontWeight: 600
    letterSpacing: "0.08em"
  mono:
    fontFamily: "ui-monospace, Cascadia Code, Consolas, monospace"
    fontSize: "12px"
rounded:
  cell: "2px"
  xs: "4px"
  sm: "6px"
  md: "8px"
  lg: "10px"
  pill: "15px"
spacing:
  hair: "3px"
  xs: "6px"
  sm: "10px"
  md: "12px"
  lg: "16px"
  gutter: "28px"
components:
  button-launch:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.fg}"
    rounded: "{rounded.md}"
    padding: "0 12px 0 10px"
    height: "30px"
  button-launch-hover:
    backgroundColor: "{colors.raised-2}"
  button-icon:
    textColor: "{colors.fg-dim}"
    rounded: "{rounded.sm}"
    size: "28px"
  button-icon-hover:
    backgroundColor: "{colors.raised-2}"
    textColor: "{colors.fg}"
  button-link:
    textColor: "{colors.accent}"
    rounded: "{rounded.xs}"
    padding: "2px 4px"
  input-search:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.fg}"
    rounded: "{rounded.md}"
    padding: "0 12px"
    height: "34px"
  switch:
    backgroundColor: "{colors.raised-2}"
    rounded: "{rounded.lg}"
    width: "36px"
    height: "20px"
  switch-on:
    backgroundColor: "{colors.accent}"
  segmented:
    backgroundColor: "{colors.ground}"
    textColor: "{colors.fg-dim}"
    rounded: "{rounded.md}"
    padding: "3px"
  segmented-selected:
    backgroundColor: "{colors.raised-2}"
    textColor: "{colors.fg}"
    rounded: "{rounded.sm}"
  card:
    backgroundColor: "{colors.raised}"
    rounded: "{rounded.lg}"
    padding: "10px 12px"
  settings-row:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.fg}"
    padding: "10px 16px"
    height: "52px"
  pill:
    backgroundColor: "{colors.ground}"
    textColor: "{colors.fg}"
    typography: "{typography.title}"
    rounded: "{rounded.pill}"
    padding: "0 14px"
    height: "30px"
---

# Design System: Screen Mods

## Overview

**Creative North Star: "The Opaque Island"**

One solid near-black shape lives on the screen edge: a strip inside the taskbar, or a small pill hanging from the top center. On hover the same shape unclips into the panel; it never spawns a second window or a floating card. The settings window speaks the same material, so a user moving between them sees one object, not two apps.

The world is dense, quiet and opaque. Text does the work: tabular numerals, three foreground steps, and a single orange accent that marks what is active, focused or launchable. Status uses GitHub's own greens plus amber and red, so connection state reads the way developers already read it. Nothing is translucent. Depth comes from two raised greys and inset hairlines, not from blur or shadow.

The build rejects the Windows Settings sidebar-of-pages pattern and glass or acrylic surfaces. Every surface is a plain stack of grouped rows or cards on the ground.

**Key Characteristics:**
- Fully opaque surfaces; no transparency, blur or acrylic anywhere.
- One accent (orange) for active controls, focus and launcher icons.
- Three-step text ramp (fg, fg-dim, fg-faint) carries hierarchy before size does.
- Inset 1px hairlines separate rows; outer drop shadows are absent.
- The collapsed and open island are one shape, morphed with clip-path.

## Colors

A near-black neutral ramp with one warm orange accent and GitHub-native status greens.

### Primary
- **Ember Orange** (accent): switches when on, slider fill and thumb, the 2px focus ring on every focusable, launcher icons, link buttons, the search field's focused border and text selection (at 35% alpha). It never fills a large area.
- **Ember Ink** (accent-ink): the switch knob on an orange track; the only text-on-accent color.

### Neutral
- **Island Ground** (ground): the island body, the settings window background, segmented-control and select wells, the preview pill.
- **Raised Slate** (raised): cards, grouped settings rows, search field, launcher buttons.
- **Raised Slate Two** (raised-2): hover fills, the selected segment, switch track when off, bar-meter tracks, scrollbar thumbs, inline code chips.
- **Hairline** (line): row dividers, input borders, the pinned header's bottom rule, gaps between stat tiles.
- **Bright Text** (fg): primary text and meter fills.
- **Dim Text** (fg-dim): descriptions, group labels, captions, row labels, idle icon buttons.
- **Faint Text** (fg-faint): placeholders, dimmed strip items, errors inside the strip, unknown status dots. Chosen to hold 4.5:1 on Raised Slate.
- **Notch Grey** (notch-grey): the collapsed top-center pill only. A mid-grey that reads on both dark and light browser tab bars, where Island Ground disappeared.

### Tertiary
- **Status trio** (ok, warn, bad): 7px status dots for connected, needs attention and error; bad also colors error messages in cards.
- **Contribution greens** (gh-0 to gh-4): GitHub dark-theme contribution levels, used only in the calendar grid and its legend.

### Named Rules
**The Opaque Rule.** Every surface color is fully opaque. The only alpha in the system is text selection, the calendar cell outline and the preview pill's crop-edge mask.

**The One Ember Rule.** Orange marks state and action only: on, focused, launchable. It is never a background panel, a heading color or decoration.

## Typography

**Body Font:** Segoe UI Variable Text (with Segoe UI, the platform system face, Inter and system-ui fallbacks)
**Mono Font:** ui-monospace (with Cascadia Code, Consolas)

**Character:** The OS's own UI face at small sizes, so the island sits beside the clock and taskbar as if native. Tabular numerals are on globally so quota counts and percentages never jitter.

### Hierarchy
- **Headline** (600, 17px, -0.01em): the settings window title only.
- **Title** (600, 13px): card headings, day-detail headings, strip pill items, percentages. Settings row titles use 500.
- **Body** (400, 13px, 1.4): all rows, labels and values. 13px is the base for every surface.
- **Caption** (400, 12px): row descriptions, status lines, preview caption, checkbox labels.
- **Label** (600, 11px, 0.08em, uppercase): settings group headings (Placement, Widgets, Launchers, General), which are real section headings above each row group. Calendar months and legend text also use 11px, in sentence case.
- **Stat** (600, 15px): the big number in calendar stat tiles.
- **Mono** (12px): command names inside descriptions, on a Raised Slate Two chip.

### Named Rules
**The Weight Before Size Rule.** Hierarchy inside the panel comes from weight (400/500/600) and the three text tones. Sizes stay between 10px and 17px.

## Layout

The island is a single flex column sized to its content (min 360px, max 900px). The window always sits at 0,0 and is sized to the island. In taskbar mode the strip is the bottom row at the taskbar height (48px default); in top-center mode the column reverses so the 34px strip hangs from the top. Panel content uses 12px padding and 10px gaps. Cards stack in one column, or two (`wide`) with full-width cards spanning both.

The settings window is one column: a sticky pinned header (title, search, live preview) over grouped row lists. Side gutters are 28px, collapsing to 16px under 700px, where only the Placement group stacks its controls under the text. Groups sit 26px apart; rows are at least 52px tall with 10px by 16px padding and a 16px gap between text and control.

The contribution calendar follows GitHub's layout exactly: 10px cells, 3px gaps, a 28px day-label column.

## Elevation & Depth

The system is flat and tonal. Depth comes from stepping ground, raised and raised-2, and from 1px inset hairlines (`box-shadow: inset 0 1px 0`) between rows. No surface casts an outer drop shadow.

### Shadow Vocabulary
- **Row divider** (`box-shadow: inset 0 1px 0 var(--line)`): between adjacent rows, above the open strip and above day detail.
- **Header rule** (`box-shadow: 0 1px 0 var(--line)`): under the sticky settings header.
- **Control ring** (`box-shadow: inset 0 0 0 1px`): unselected switch track, segmented well and selected segment.
- **Thumb halo** (`box-shadow: 0 0 0 3px var(--raised)`): separates the slider thumb from its track.

### Named Rules
**The Hairline Not Shadow Rule.** Separation is a 1px line in Hairline grey. Blur shadows, glows and floating elevation are not part of this world.

## Shapes

Soft rectangles at small radii, scaled to the element: 2px calendar cells, 3px meter bars, 4px code chips and link buttons, 6px icon buttons and segments, 7 to 8px inputs and launchers, 10px cards and row groups and the preview tile, and a fully rounded 15px pill. The island's own corners are set per edge from JS so the collapsed clip matches the taskbar strip or notch, and the open panel rounds only its free corners. Status dots and switch knobs are circles.

Icons are one hand-drawn set on a 24px grid at 1.75 stroke with round caps and joins, rendered at 16px (14px in selects, 13px in link buttons) in currentColor.

## Components

### Buttons
Quiet and solid; they read as part of the panel, not as calls to action.
- **Launch button:** Raised Slate fill, Hairline border, 8px radius, 30px tall, 500 weight, with an orange 16px icon leading. Hover moves to Raised Slate Two; press scales to 0.97.
- **Icon button:** transparent, Dim Text, 6px radius, 28px square (26px in the calendar header). Hover fills Raised Slate Two and brightens the icon. Disabled drops to about 25 to 30% opacity.
- **Link button:** orange text, no fill; hover underlines with a 3px offset. Inside day lists it starts as Bright Text and turns orange on hover.
- **Settings link:** Faint Text with icon, right-aligned at the panel foot; hover fills Raised Slate.

### Cards / Containers
- **Corner Style:** 10px.
- **Background:** Raised Slate on Island Ground.
- **Shadow Strategy:** none; see Elevation & Depth.
- **Internal Padding:** 10px by 12px; settings row groups clip their rows inside a 10px rounded block.
- **Rows inside cards:** a 96px label column, a fluid meter, and a trailing value. Meters are 6px tracks in Raised Slate Two with a Bright Text fill that animates width over 400ms.

### Inputs / Fields
- **Search:** 34px, Raised Slate, Hairline border, 8px radius, search icon in Faint Text. Focus-within turns the border orange.
- **Select:** 32px, Island Ground well, Hairline border, 7px radius, custom chevron icon at right.
- **Switch:** 36 by 20px track. Off is Raised Slate Two with a 1px ring and a Dim Text knob. On is a solid orange track with an Ember Ink knob that slides 16px.
- **Segmented control:** Island Ground well with a 3px inset and a 1px ring. The selected segment lifts to Raised Slate Two with a ring.
- **Slider:** 4px track filled orange up to the value, 16px orange thumb with a 3px Raised Slate halo, value readout in Dim Text.
- **Checkbox:** native box with orange accent-color, 12px Dim Text label.
- **Focus:** every focusable control shows a 2px orange outline at a 2px offset (1px for segments).

### Settings Row
Each row has a title, an optional caption-size description, and a right-aligned control cluster. Widget rows add a status line: a 7px dot (ok, warn, bad or faint) plus a truncating caption. Search dims non-matching rows to 32% opacity and hides groups with no matches.

### The Island (signature)
One opaque element whose clip-path insets and four corner radii are set from JS to the collapsed strip or pill. Opening animates the clip to the full panel over 300ms (collapse 200ms) on `cubic-bezier(0.23, 1, 0.32, 1)`. Content fades in after a 60ms delay and rises 8px (falls 8px in top-center mode). The collapsed top-center notch uses Notch Grey and crossfades to Island Ground when it opens. Under reduced motion the clip snaps and content only fades.

### Live Preview (settings)
A 92px strip of the real screen edge at real scale, not a scaled-down monitor. It draws a mock taskbar or browser tab row, the notch, and the actual strip pill with live values. When the pill runs past the tile edge, that edge fades out over 56px so it reads as a crop.

### Contribution Calendar
GitHub's dark-theme grid with gh-0 to gh-4 fills, 2px corners and a faint inner outline. Hover outlines the cell in Dim Text; selection uses a 2px Bright Text outline. Below it sit a legend, a four-tile stat strip divided by 1px Hairline gaps, and a day-detail list.

## Do's and Don'ts

### Do:
- **Do** keep every surface opaque: Island Ground (#111113), Raised Slate (#1b1b1e), Raised Slate Two (#242428).
- **Do** use orange (#f08c3c) only for on-state, focus, launch icons and links.
- **Do** separate rows with 1px inset Hairline lines (#2a2a2f), not gaps plus shadows.
- **Do** build at 13px base with tabular numerals, using weight and the three text tones for hierarchy.
- **Do** draw new icons in the shared 24px, 1.75-stroke round-cap set and render them in currentColor.
- **Do** show tool connection state with the 7px status dot in ok, warn or bad.
- **Do** animate the island with clip-path on the shared ease-out curve, and honor reduced motion.

### Don't:
- **Don't** use translucency, backdrop blur or acrylic on any surface.
- **Don't** add outer drop shadows or glows for elevation.
- **Don't** split settings into a sidebar of pages or a first-run wizard; keep one grouped, searchable column.
- **Don't** use Island Ground for the collapsed top-center notch; it vanishes on dark tab bars. Use Notch Grey (#55555e).
- **Don't** introduce a second accent hue; status colors are for status only.
