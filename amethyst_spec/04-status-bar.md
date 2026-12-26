# 04 — Status bar

What the status bar shows, in what order, and how it is styled. Modelled on
Obsidian 1.16.2 desktop.

## Placement and geometry

- Fixed to the **bottom-right** of the window, overlaying the root split (it
  does not reserve layout height).
- Row, right-aligned (`justify-content: flex-end`), `gap: 4px`.
- `min-height: 18px`; padding 4 px all around, plus 8 px on the trailing edge
  when the window is not fullscreen.
- Background `--status-bar-background` (= `--background-secondary`, dark
  `#282828`, light `#f6f6f6`); text `--status-bar-text-color` (= `--text-muted`);
  `font-size: 12px`; `font-variant-numeric: tabular-nums`; user-select none.
- Border: 1 px top and 1 px left, in `--divider-color`; top-left corner radius
  **8 px** (`--radius-m 0 0 0`).
- z-index: status-bar layer (above editor and dividers). Hidden in screenshot
  mode.
- Each item (`.status-bar-item`): inline-flex, align-items center, padding
  `3px 4px`, 4 px radius, `line-height: 1`; clickable items show the pointer
  cursor and hover background. Empty items are hidden.
- Inside the word-count item, the word and character segments are separate
  spans with `margin-inline-end: 8px` between them (`--size-4-2`).

## Content and order (left → right)

The status bar is built by appending items in plugin load order, so the default
Obsidian 1.16.2 bar appears right-aligned with the following order from the
left of the group to the right edge:

| # | Source | Text / icon | Visibility | Click action |
|---|---|---|---|---|
| 1 | Backlinks | `N backlink` / `N backlinks` | Visible while a file is active; hidden when no file | Opens the Backlinks view in the right sidebar |
| 2 | Properties | `N property` / `N properties` | Visible only when the active file has YAML frontmatter properties (count > 0; hidden otherwise) | Opens the Properties view in the right sidebar for the active file |
| 3 | Editor status | Icon only: **book-open** = Reading view, **edit-3** = Live Preview, **code-2** = Source mode | Only for Markdown files in the active view; hidden otherwise | Opens a small menu to switch between Reading / Live Preview / Source |
| 4 | Word count | `N word` / `N words` | Shown for Markdown and plain-text files; hidden for other views | — |
| 5 | Character count | `N character` / `N characters` | Same item/condition as word count (second segment in the same status item) | — |
| 6 | Sync (if enabled) | Sync icon / "Syncing…" status | Only when the Sync core plugin is enabled and configured | Opens sync status |
| 7+ | Community plugins | Plugin-defined | Plugin-defined | Plugin-defined |

Notes on the order and behaviour:

- The three count items (3–5) are the ones that change per active file.
  Backlinks (1) and properties (2) also update when the active file or its
  metadata changes, and both are hidden when there is no active file.
- Item 5 follows item 4 without a separator other than the 8 px margin — it
  reads as "`1,234 words`  `5,678 characters`".
- Number formatting is locale-aware (thousands separators).
- Word count: counts Unicode word tokens (sequence of letters/digits/connectors
  and non-Latin scripts), matching the editor's word-count helper. Character
  count: the length of the counted text.
- Both counts ignore the leading YAML frontmatter block. When text is selected
  in the editor, the counts reflect **only the selection**; otherwise they
  reflect the whole document. Recalculation is debounced (~200 ms).
- **Reading time is not a core Obsidian status-bar item**; an implementation
  that displays reading time is adding non-standard content. The standard bar
  shows word count + character count (not reading time).
- File/folder counts for the vault are *not* in the status bar; they appear in
  the vault-switcher hover tooltip in the left sidebar.
