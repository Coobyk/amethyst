# 01 — Window layout

Behavioural and geometric spec for the main window, modelled on Obsidian 1.16.2
on desktop. All sizes are CSS pixels at 100% UI zoom; colour names refer to the
token values in `05-theme-tokens.md`.

## Window tree (left → right)

The app shell is a single horizontal flex row filling the viewport:

| Region | Role | Width | Collapsible |
|---|---|---|---|
| Left ribbon (`.workspace-ribbon.mod-primary`) | Vertical icon strip: vault-level shortcuts at the top, Settings gear at the bottom | **44 px** (`--ribbon-width`) | Whole ribbon hidden via "Show ribbon" setting → 0 px |
| Left sidebar (`mod-left-split`) | Icon-tabbed panel (File explorer, Search, Bookmarks, …). Default open with File explorer | **300 px** default, user-resizable, **min 200 px** | Yes, collapses to 0 |
| Root split (`mod-root`) | Note panes; 1 or more tab groups split vertically or horizontally | fills remaining width | Never collapses |
| Right sidebar (`mod-right-split`) | Backlinks, Outline, Properties, … | **300 px** default, resizable, min 200 px | Yes, collapsed on a fresh vault |
| Right ribbon | Mirrors the left ribbon when the ribbon position is set to right | 44 px when shown | Hidden by default |
| Status bar | Fixed overlay at bottom-right of the window | content-sized | Hidden by CSS in screenshot mode |

In DOM order the shell lays out: left ribbon, left split, root split, right
split, right ribbon. The status bar is a separate fixed element, not a flow row.

## Top strip and title

- The top **40 px** (`--header-height`) of the window is the tab-strip row of
  each pane. Its background is the titlebar colour (`--background-secondary`),
  and it is an OS window drag region wherever no tab or button sits.
- **Window title** lives in the OS title bar (title = vault name). When the app
  uses its own frameless ("Obsidian frame") chrome, the 40 px strip doubles as
  the in-app title bar: title text is centred, 13 px, 85% opacity, ellipsis,
  with 125 px left/right padding to clear the window buttons; back/forward
  history arrows sit at the left, window buttons at the right.
- **Vault name / switcher** is not in the top strip. It sits in the **bottom of
  the left sidebar** ("vault profile", see below).

## Left ribbon

- Width **44 px**; starts **below** the 40 px top strip (a 40 px band of
  titlebar colour is drawn above it by the ribbon's top spacer). The top strip
  and ribbon are visually one continuous column.
- Background: `--ribbon-background` (= `--background-secondary`). 1 px right
  border in `--divider-color`. Padding `8px 4px 12px`; vertical gap 4 px.
- Top action group (`.side-dock-actions`): icon buttons stacked vertically,
  centred; bottom group (`.side-dock-settings`) pushed to the bottom with
  `margin-top: auto`. Both groups use a 6 px vertical gap.
- Buttons: 28×24 px hit box (16 px icon inside 6 px horizontal / 4 px
  vertical padding), 4 px radius, icon stroke 2 px, icon colour `--text-muted`
  at 85% opacity; hover raises opacity to 1 and shows an icon-colour shift;
  active state uses `--text-normal`.
- When the sidebar is collapsed the ribbon stays visible (its actions still
  open the sidebar) but its background switches to
  `--ribbon-background-collapsed` (= `--background-primary`), blending with
  the editor instead of the sidebar.
- "Show ribbon" off: `--ribbon-width` becomes 0 and the ribbon is `display:
  none`.
- Right ribbon: identical geometry on the right edge, only present when the
  ribbon is configured on the right.

## Sidebars

- Default width **300 px**; remembered per side as an absolute pixel width. The
  width can be changed by dragging the split handle at the sidebar's inner edge
  (1 px visible divider, 3 px hit area, `col-resize`, accent colour while
  dragging). Width is clamped to **200 px minimum** and **80% of the window
  width maximum**; dragging the handle below 50 px collapses the sidebar, and
  dragging a collapsed handle out past 200 px expands it.
- Collapse: the sidebar animates its width from the stored size down to 0 over
  **140 ms** with a subtle spring/swing easing, then hides. Layout is saved and
  a `is-sidedock-collapsed` state is kept. Expanding reverses the animation to
  the last stored width.
- Expanded sidebar structure, top to bottom:
  1. **Sidebar tab strip** — same 40 px strip geometry as note panes, but tabs
     are **icon-only** (title text hidden, 16 px icon). Tab headers have no
     active pill background; the active tab is shown with a 6.7% tinted
     background and focused icon colour. 3 px gap between sidebar tabs.
  2. **View content** — fills the rest (see "Pane content" below).
  3. **Vault profile footer** (left sidebar, desktop only).
- Collapsed sidebars are removed from the flex row (width 0), so the root split
  grows to fill the space.
- Both sidebar splits may themselves contain more than one tab group (drag a
  tab to a side of the sidebar), but a fresh vault has one leaf per side.

### Vault profile footer (bottom of left sidebar)

- Background `--background-secondary`, 1 px top border in `--divider-color`,
  padding 8 px, flex row, space-between, gap 4 px, `flex: 0 0 auto`.
- Left: clickable vault switcher row — 16 px `chevrons-up-down` icon, then the
  **vault name** (13 px, weight 500, `--text-normal`), padding 4 px 8 px, 4 px
  radius. Hover/active menu gives a 6.7% hover background.
  - Click opens a menu listing all known vaults (current vault checked), then a
    separator and "Manage vaults…".
  - Hover tooltip shows the vault base path, file count and folder count.
  - Right-click opens a small menu: "Show in system explorer", "Copy vault
    path".
- Right: two 16 px icon buttons — **Help** (life-ring) and **Settings** (gear).
  Help opens the help dialog; Settings opens the Settings modal.

### Sidebar toggle placement

- There are two toggle buttons: left (panel-left icon) and right (panel-right
  icon, mirrored). Icon is 16 px inside a strip-height button (39 px tall),
  centred, with 4 px padding.
- The **left toggle** is placed at the **start of the left sidebar's tab
  strip** while the left sidebar is open; when the sidebar is collapsed it is
  prepended to the **root pane's top-left tab strip**. If the ribbon is hidden
  or the window chrome requires it, it sits at the top of the ribbon instead.
- The **right toggle** is appended to the **end of the active pane's tab strip**
  when the right sidebar is collapsed, and to the end of the right sidebar's
  tab strip while open.
- Left-click toggles the sidebar. Right-clicking the left toggle opens a small
  menu with checkboxes for "Left sidebar" and "Ribbon". Right-clicking the
  right toggle has a checkbox for "Right sidebar".

## Root split and panes

- The root split fills the space between sidebars. Default direction is
  **vertical** (children arranged side by side as columns). Switching the split
  to **horizontal** stacks child panes in rows.
- Each pane is a **tab group** (`workspace-tabs`): it owns one tab strip plus
  the active leaf. A pane is either one note/tab or a stack of tabs with one
  active.
- Splitting:
  - "Split right" creates a **vertical** split: a new tab group is inserted
    immediately to the right of the current tab group, and the active leaf's
    view state is duplicated into it (same file, same mode, same scroll
    position), focused.
  - "Split down" creates a **horizontal** split: the new group goes below.
  - Splits can nest arbitrarily; each split node has a direction and children
    with flex proportions.
- Resizing:
  - Neighbours are separated by a **1 px** divider (`--divider-width`) with a
    **3 px** transparent hit area (`--divider-width-hover`) and a
    `col-resize` / `row-resize` cursor.
  - While dragging, the handle is highlighted in `--color-accent`; the two
    adjacent panes trade size, and no pane may be smaller than **200 px**.
  - Double-clicking a divider clears all custom proportions so the split's
    children become equal again.
  - The vertical divider's height excludes the 40 px top tab strip
    (`calc(100% - 40px)`), so the top strip stays full-width across the split.
- Dragging a tab over a pane:
  - Hover within the outer **1/3** of a pane (minimum 40 px band) previews a
    drop overlay on that edge: left/right for a vertical split, top/bottom for
    a horizontal split, then splits there. Dropping in the centre moves the
    tab into that pane's tab group.
  - If the target is a collapsed sidebar, the preview overlay is shown on the
    sidebar toggle button.
- A fresh window has a single root pane containing one empty tab. The status
  bar overlays the root split at the bottom-right (see `04-status-bar.md`).

## Pane content (top → bottom)

1. **Tab strip** — 40 px; see `03-tabs.md` for details.
2. **View header** — 40 px, `display: flex`, `align-items: center`, padding
   `0 12px`, gap 8 px, background `--background-primary`, 1 px transparent
   bottom border (can be made visible per theme). Shown by default; hidden if
   Settings → Appearance → "Show view header" is off.
   - Left: **back** and **forward** navigation arrows (16 px icons, disabled
     when no history); then the **breadcrumb path** (parent folders as 13 px
     `--text-muted` chips with 2 px 4 px padding and 4 px radius, separated by
     faint `/`; hovering a crumb highlights it with a 6.7% background) and the
     **note title** (13 px, weight 400, `--text-muted`, ellipsis; becomes
     `--text-normal` in the focused active pane; editable in place on click).
   - Right: **view actions**, right-aligned, 16 px icons. For Markdown notes
     there is one button: a book icon (in editing → switch to reading view) or
     a pencil icon (in reading → switch to editing), with a tooltip.
   - Back/forward and the title area take only the width needed; the title
     container is `flex: 1`, min-width 0 and truncates with ellipsis.
3. **View content** — height `calc(100% - 40px)`.
   - Default (non-Markdown views): padding `12px 12px 32px`, `overflow: auto`.
   - Markdown: padding 0, overflow hidden; scrolling happens inside the editor
     / reading pane.
   - File-explorer, search and other sidebar list views: padding 0, flex
     column.
4. **Editor page metrics** (Markdown leaf): the scroller has 32 px padding on
   all sides (`--file-margins`, both axes 32 px). With "Readable line length"
   on (the default), the content column is centred and capped at **700 px**
   (`--file-line-width`). Sidebar-embedded Markdown uses 20 px margins and a
   0.9× font scale.
5. The bottom-right **status bar** floats over this area and does not resize
   the pane.

## Sizing summary

| Token | Value |
|---|---|
| Top strip / tab strip / view header height | 40 px |
| Left/right ribbon width | 44 px (0 when hidden) |
| Sidebar default width | 300 px |
| Minimum pane / sidebar width | 200 px |
| Divider visible width / hit width | 1 px / 3 px |
| File line width (readable line length) | 700 px |
| Editor margins | 32 px (20 px in sidebars) |
| Status bar min-height | 18 px |

## Behaviour notes

- Sidebar open/closed state, widths, split directions, split proportions and
  open tabs are persisted in the per-vault workspace state and restored on
  launch.
- Collapsing a sidebar that owns the active leaf moves focus to the most
  recent leaf in the root split.
- Resizing sidebars or panes keeps proportions as percentages of the split;
  unset proportions are equal shares.
- On narrow/mobile layouts the two sidebars become slide-over drawers instead
  of taking horizontal width, and the tab strip's own new-tab/tab-list buttons
  are hidden in favour of a single tab switcher. This spec targets desktop
  behaviour.
