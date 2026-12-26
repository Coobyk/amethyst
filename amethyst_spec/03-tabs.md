# 03 — Tabs

Geometry and behaviour of the tab strip that sits at the top of every pane
(root tabs and sidebar tabs), modelled on Obsidian 1.16.2.

## Strip geometry

| Property | Value |
|---|---|
| Strip height (`.workspace-tab-header-container`) | **40 px** (`--header-height`) |
| Strip background | tab-container background (= titlebar background = `--background-secondary`) |
| Bottom border | 1 px solid `--divider-color` (`--tab-outline-color`) |
| Horizontal padding | 8 px left, 8 px right (`--tab-container-padding-*`) |
| Tabs row inset | margin-top **5 px**, margin-bottom −1 px; padding-top 1 px; root has 6 px left/right inner padding |
| Tab strip alignment | left-aligned flex row; tabs grow to fill, then a flex spacer pushes the new-tab/overflow controls right |

- Each root tab header: `flex: 1 1 0`, `min-width: 0`, `max-width: 320 px`,
  nominal width 200 px, `padding: 1px 4px 4px`.
- Result: the tab's visible face is roughly **28–29 px** tall inside the 40 px
  strip, with 1 px top and 4 px bottom gap reserved for the active curve.
- A tab group with a single tab still fills the strip width up to the 320 px
  cap; the rest of the row is empty draggable/spacer area.
- Root strip inner content is clipped (`overflow: clip`, 20 px clip margin) —
  tabs never draw outside the strip.
- Sidebar tab strips use the same 40 px container but tabs are icon-only:
  no text, 6 px inner padding, 3 px gap between tabs, transparent backgrounds
  and no active tab outline. The active sidebar tab gets a 6.7% tinted
  background.

## Tab shape and colours

- **Inactive tab**: transparent background; text `--text-faint` (dark
  `#666666`, light `#ababab`); hover shows the inner face in the 6.7% hover
  colour; inner face radius 4 px (`--radius-s`).
- **Active tab**: background `--background-primary` (dark `#1C1C1C`, light
  `#ffffff`), 1 px outline in `--divider-color`, `border-radius: 10px 10px 0 0`
  (`--tab-radius-active`), `z-index: 1`, sitting flush on top of the content
  area.
- Active tab text:
  - focused window: `--text-normal` (dark `#dadada`, light `#222222`);
  - unfocused window: `--text-muted`;
  - highlighted tab (e.g. tab matching a search/hover state): `--text-accent`.
- The active tab has **concave "ears"**: below its left and right edges are
  20 px × 20 px circular fillets filled with `--background-primary` and
  ringed with the same 1 px divider outline, so the active tab appears fused to
  the pane. The same treatment is applied to the strip's next/previous tab
  edge (the tab immediately before the active one gets a 10 px bottom-right
  radius) to keep the outline continuous.
- Hover on a tab: the inner face gets the 6.7% tinted hover background; no
  outline unless it becomes active.
- Each tab ends with a 1 px × 1em vertical divider line in
  `--tab-divider-color` (= `--background-modifier-border-hover`); it is hidden
  behind the active tab's face.
- Tab font: `13 px`, weight 400, white-space nowrap, left-aligned, ellipsis,
  `unicode-bidi: plaintext`. The title column takes all available width.
- Tab icons (non-Markdown views only — canvas, PDF, graph, image, etc.):
  14 px icon, 4 px right padding, icon colour muted at 85% opacity. Markdown
  and empty tabs hide the tab icon.
- Optional status/pin icons sit in a small cluster at the tab's end, sticky to
  the right edge (14 px icons; accent colour). Pinned tabs show a pin icon.

## Close button

- Only the **active tab** shows a close button in a regular root tab strip
  (inactive tabs do not render it). The close button is a 16 px `×` icon
  (`--icon-s`) inside a 20 px hit area (2 px padding, 8 px radius), sticky to
  the tab's right edge.
- Close button colour: `--text-muted` on active/hover; hover background = 10%
  accent (`--background-modifier-active-hover`).
- Clicking `×` closes the tab. **Middle-clicking** a tab header also closes it.
  Closing the last tab in a pane leaves one empty tab (`Untitled`/empty view).
- Pinned tabs are not closed directly: `Mod+W` unpins them first.
- Programmatic close asks to save unsaved changes if any (not applicable to
  autosaved notes).

## New tab button

- A `+` icon button (16 px icon, 4 px padding, 4 px radius) sits directly at
  the right end of the tabs row, before the spacer.
- Wrapper spacing: margin-left **8 px**, margin-right **4 px**; wrapper
  padding 8 px top / 6 px bottom (vertically centres the 16 px icon in the
  40 px strip).
- Clicking **new tab** appends an empty tab at the end of the current tab
  group and focuses it (the empty view shows the vault name/placeholder until a
  file is opened). `Mod+T` does the same.
- The button is hidden in sidebar tab strips and in stacked mode it sits at the
  bottom of the vertical tab rail.

## Overflow and tab list

- Tabs do not use a horizontal scrollbar in normal mode. Because every tab is
  `flex: 1 1 0; min-width: 0`, opening more tabs **shrinks** them evenly below
  the 200 px nominal width; titles truncate with ellipsis. At extreme counts the
  tabs collapse to icon-sized slivers.
- Tab widths are **locked to their current pixel widths while a tab is being
  dragged** (so the strip doesn't reflow mid-drag), then animate back to flex
  sizing on mouse-leave (250 ms).
- At the far right of the strip, after the spacer, is the **tab list** button
  (16 px chevron-down). Clicking opens a dropdown menu:
  - the list of all tabs in this tab group, in order, each with its icon and
    title, the active one checked;
  - a section for "Stack tabs" / "Unstack tabs";
  - tab group actions (close group, move to new window, etc.).
- The tab list is the way to switch to a tab that has shrunk too far to read.

## Drag reorder and moving tabs

- Press-and-drag a tab header: movement beyond **5 px** starts the drag. The
  drag ghost shows the view icon + up to 60 characters of the tab title (or a
  count for multi-selection). The source tab is visually marked as dragged and
  width locking prevents reflow.
- **Within a tab group**: drop position is computed from the pointer's x
  position relative to tab midpoints; the tab is inserted at that index and
  becomes active. Reordering updates the tab order and persists.
- **Onto a pane**: the target pane is divided into drop zones:
  - centre (middle third) → move the tab into that pane's tab group at the
    computed insert index;
  - outer 1/3 bands (minimum 40 px) → show a translucent split preview overlay
    on that edge and split that pane, moving the tab into the new pane
    (left/right edge → vertical split; top/bottom → horizontal split).
  - The top tab-strip band counts as a centre drop (not a top split) unless the
    pointer is near the pane's very top edge.
- **Onto a sidebar**: dropping a tab on the left/right sidebar (or its tab
  strip) moves it into that sidebar's tab group; sidebar tabs are icon-only in
  the strip.
- Tabs can be dragged out into a new window; external files dropped on the tab
  strip open as new tabs (each file gets its own tab).
- Reordering/re-parenting updates the active leaf: the dropped tab becomes the
  active tab in its new group.

## Tab context menu and shortcuts

- Right-clicking a tab opens a menu with at least: "New note to the right",
  "New tab", "Rename", "Move to new window", "Close", "Close other tabs",
  "Close all tabs", "Pin tab"/"Unpin tab", and "Stack tabs"/"Unstack tabs".
- Default keyboard shortcuts: `Mod+T` new tab, `Mod+W` close tab,
  `Mod+Shift+T` reopen closed tab, `Ctrl+Tab` / `Ctrl+Shift+Tab` (mac:
  `Cmd+Shift+]` / `Cmd+Shift+[`) next/previous tab, `Mod+1…8` switch to tab,
  `Mod+9` last tab.

## Stacked tabs (alternate layout)

- Setting "Stack tabs" on a tab group moves the tab strip to a **vertical
  rail on the left edge of the pane**:
  - header rail width **40 px** (`--tab-stacked-header-width` = header height);
  - tab faces are 40 px wide, full height slices, vertical text
    (`writing-mode: vertical-lr`, `text-orientation: mixed`, rotated 0°),
    13 px font;
  - the pane content is fixed at **700 px** wide (`--tab-stacked-pane-width`)
    and the group scrolls horizontally as needed;
  - tab dividers are 1 px shadows on their left edge; the new-tab control sits
    at the bottom of the rail.
- This is opt-in per tab group and not the default layout.
