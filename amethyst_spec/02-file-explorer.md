# 02 — File explorer

Behavioural spec for the File explorer view (default tab of the left sidebar),
modelled on Obsidian 1.16.2.

## Structure

From top to bottom inside the sidebar leaf (below the sidebar tab strip):

1. **Header** (`.nav-header`) — padding **8 px**, contains a horizontal button
   row (`.nav-buttons-container`, `flex-wrap: wrap`, gap **2 px**).
2. **File tree** (`.nav-files-container`) — fills the rest and scrolls
   vertically; horizontal overflow hidden. Padding `4px 12px 24px 12px`
   (bottom is at least 24 px, or the safe-area inset). `scroll-padding-block:
   8px`.

### Header actions (left → right)

Each is a 16 px icon button (4 px 6 px padding, 4 px radius, 28×24 px hit box,
icon stroke 2 px at 85% opacity). Hover = 6.7% tinted background; active/toggled
= 10% accent background with focused icon colour.

1. **New note** — pencil icon. Creates a note and opens it in a new tab (see
   "New note naming").
2. **New folder** — folder-plus icon. Creates a folder (vault root unless the
   current-folder rule applies) and immediately starts inline rename in the
   tree.
3. **Sort order** — dropdown button showing the current sort icon. Opens a
   menu of six options with a checked mark on the active one:
   - "File name (A to Z)" — default
   - "File name (Z to A)"
   - "Modified time (new to old)"
   - "Modified time (old to new)"
   - "Created time (new to old)"
   - "Created time (old to new)"
   The chosen sort is saved per vault.
4. **Auto-reveal active file** — toggle (highlighted while on, default off).
   When on, opening a file expands its ancestors and scrolls the row into view.
5. **Collapse all / Expand all** — one toggle button; icon is chevrons-down-up
   while anything is expanded and chevrons-up-down when all are collapsed.
   Clicking collapses every folder (or expands all). Fold state is persisted in
   the workspace state.
6. **Search** — magnifier at the far right. Clicking reveals an inline text
   input in the header. Typing filters the tree live using the full vault path
   (case-insensitive fuzzy/substring-style matching, same query grammar as
   search). Non-matching rows are hidden; folders that contain matching
   descendants stay visible; clearing the input restores the full tree.

Right-clicking the empty area of the tree opens the root file menu (New note,
New folder, …) and clears the selection.

## Rows

- Tree items are plain rows; **no file-type icon is shown** for ordinary
  Markdown notes. Folders get a disclosure chevron (see "Collapse/expand").
  A 16 px icon slot exists for special/registered file types if the app wants
  to show one (with 6 px right margin), but Obsidian leaves it empty by
  default.
- Row (`.tree-item-self`):
  - `font-size: 13px`; `line-height: 1.3`; `white-space: pre`;
  - `padding: 4px 8px 4px 24px`; `margin-bottom: 2px`; `border-radius: 8px`;
  - result: a row of about **25 px** plus 2 px gap → **~27 px** pitch;
  - single line, ellipsis at the end; names are never wrapped.
  - text colour `--text-muted`; on hover `--text-normal` and 6.7% tinted
    background; the active (currently open) file keeps `--text-normal` and the
    hover background; a multi-selected row uses a 15% accent background.
- Non-Markdown files whose extension is not a registered view show a right-
  aligned **extension tag**: 9 px uppercase, weight 600, letter-spacing .05em,
  `--text-faint`, 4 px horizontal padding (e.g. `ZIP`). Files with unsupported
  types are hidden unless "Show all file types" is on.
- Folder names are shown by base name (root is never drawn as a row). File
  names are shown without the `.md` extension; other extensions show their
  extension as part of the name (or in the tag above).
- While renaming, the row's text becomes an inline editable field: no
  ellipsis, 2 px focus ring in `--interactive-accent`; `Enter`/blur commits,
  `Escape` cancels; invalid characters or a conflicting name show a notice and
  keep the field open.

## Indentation, chevron and guides

- Nested children container: `margin-left: 12px`, `padding-left: 4px`, and a
  **1 px** left border used as the indentation guide. Net indent per level =
  **16 px**. Guide colour = 12% of the foreground colour (12% white in dark
  theme, 12% black in light theme); it runs the full height of the children
  block.
- Root-level rows therefore start at 12 px container padding + 24 px row
  padding = **36 px** from the sidebar edge to the text start.
- Folder disclosure chevron:
  - a 10×10 px triangle SVG with 4 px stroke, placed inside a 16 px slot;
  - slot is absolutely positioned 20 px left of the content start (so it sits
    in the 24 px left padding);
  - points right when collapsed, rotates to point down when expanded;
  - colour `--text-faint`, opacity 0.85; chevron click toggles collapse without
    changing selection.
- Clicking a folder row (without a modifier) toggles collapse **and** selects
  it. New folders are collapsed by default; vault folders remember their fold
  state. Fold state changes are saved after a short debounce.
- Expanding a folder does not auto-close its siblings.

## Ordering

- **Folders always come first**, sorted naturally (case-insensitive, numeric-
  aware) by name. Files follow, ordered by the active sort setting.
- Hidden dot files/folders are not listed unless the vault's "Show all file
  types"/dot-file behaviour allows it.

## Selection and opening

- **Single click** on a file: selects it, opens it in the **current** tab (if
  the file is already active in that pane nothing is reloaded), and focuses the
  pane. A file row shows `is-active` while it is the active file. Single click
  on a folder row selects it and toggles its collapse.
- **Mod+click** (Ctrl on Windows/Linux, Cmd on macOS) on a file: opens it in a
  **new tab** in the same pane. `Mod+Alt+click` opens it in a new split;
  `Mod+Alt+Shift+click` opens a new window.
- **Shift+click**: range-select from the last anchor/focused row to the clicked
  row (visual order, including visible descendants).
- **Alt+click**: toggle that row in the multi-selection without opening it.
- **Middle click** (`auxclick`): opens the file in a new tab.
- Clicking empty space below the tree clears the selection.
- Selected rows use the 15% accent background and `--text-normal` text; the
  active/open row uses the 6.7% hover background.
- When the explorer's sidebar leaf is the active leaf, the focused row shows a
  2 px ring in `--background-modifier-border-focus`; while inline-editing the
  ring becomes `--interactive-accent`.

## Keyboard navigation

The tree registers its own keyboard scope; registration order matters where
keys overlap with the app.

| Key | Action |
|---|---|
| `ArrowDown` / `ArrowUp` | Move focus to the next / previous visible row. With `Shift`, also range-select from the previous focused row. With `Mod`, open the newly focused row too. |
| `ArrowLeft` | On an expanded folder: collapse it. On a collapsed folder: focus its parent. On a file: focus its parent folder. If the parent is the root, collapse all. |
| `ArrowRight` | On a collapsed folder: expand it. On an expanded folder: focus its first child. On a file: open it (same as Space/Enter). |
| `Enter` | Windows/Linux: open focused row. macOS: start rename (see below). |
| `Space` | Open focused row. |
| `F2` | Start inline rename of the focused row. |
| `Escape` | Clear the multi-selection. |
| `Delete` (Windows/Linux) / `Mod+Backspace` (macOS) | Delete the selected rows (with confirmation/trash rules). |
| `Mod+Enter` | Open focused row in a new tab. |

- Keyboard focus is shown as the same 2 px ring as above; focus does not move
  when using the mouse to select unless the row is clicked.
- On macOS `Enter` starts rename because the native convention for opening is
  Space/click.

## New note naming

- Triggering "New note" (header button, `Mod+N`, or the file context menu)
  creates an empty Markdown file:
  - Parent folder: follows Settings → Files & links → "Default location for
    new notes" — vault root (default), same folder as the current file, or a
    specified folder.
  - Base name: **"Untitled"** (localised). If that path exists, the vault
    path resolver appends a space and the first free number: `Untitled 1`,
    `Untitled 2`, … (checked case-insensitively). Same rule for folders
    ("Untitled 1" etc. after an existing "Untitled").
  - A configured template file, if any, is copied into the new note.
  - The new note is opened immediately in a **new tab**, with its inline title
    focused and fully selected so typing replaces "Untitled". (For files with
    no registered view type the row instead enters inline rename in the tree.)
- Creating a new note inserts it into the correct sorted position, expands its
  ancestor folders, and scrolls it into view.
- Creating a folder creates it (root or current folder per the menu), then
  starts inline rename in the tree with the "Untitled" name selected. Empty
  folders persist to disk.

## Drag and drop

- Dragging starts on a row of the current multi-selection (or on a single row).
  The drag ghost shows `"N files"`, `"N folders"`, or
  `"N files and N folders"`. Source rows get a dragged style.
- While dragging:
  - pointer over a folder highlights that folder (10% accent background and
    accent text on the row + chevron);
  - pointer over a collapsed folder auto-expands it after **750 ms** hover;
  - a horizontal drop line (`2 px`, accent) appears between rows when the
    pointer is above/below (not inside) a target, allowing precise placement in
    a folder or reordering files inside a folder.
- Dropping on/in a folder **moves** the dragged items into that folder; dropping
  on the blank area of the tree moves them to the vault root. Dropping a folder
  into itself or a descendant is refused. Name collisions are de-duplicated by
  the vault's unique-path rule.
- Dropping moves files into the destination (it never copies); the context menu
  offers "Make a copy" for duplication.
- Files dragged out of the explorer into the editor insert a link/embed at the
  drop position; dropping into a pane's tab strip opens them as tabs. Dragging
  files from the OS into the explorer imports them (held modifier copies).
- Multi-selected rows move together.
