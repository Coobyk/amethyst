# 08 — Command Palette

Behavioural spec for the "Command palette" modal, modelled on Obsidian
1.16.2.

## Purpose and opening

- Core plugin (`command-palette`, default enabled).
- Default hotkey: `Mod+P`.
- Also from the ribbon (command icon), the mobile toolbar, and the
  `command-palette:open` command.
- Opened as a top-anchored, suggestion-style modal: input on top, scrolling
  list below, shortcut hints at the bottom.
- The input is focused immediately and any previous query is selected.
- The modal shows commands that are currently *available*: commands whose
  `checkCallback` returns false (e.g. "Toggle pin" with no tab, editor-only
  commands with no editor) are hidden or disabled for the current context.

## Layout

```
┌───────────────────────────────────────────────┐
│ [ Select a command...                        ] │  ← search input
├───────────────────────────────────────────────┤
│ 📌 Command name                     Ctrl+...   │  ← pinned (in order)
│    Command name                     —          │  ← recent / alphabetical
│    Editor: Toggle bold               Ctrl+B   │  ← category prefix muted
│ ...                                            │
├───────────────────────────────────────────────┤
│ ↑↓ navigate · ↵ run                           │
└───────────────────────────────────────────────┘
```

- Placeholder: `Select a command...`.
- Empty state: `No commands found.`
- Each row shows:
  - The command name. When the name has the form `Category: Name`, the
    `Category:` prefix is rendered in a muted "prefix" style and the rest in
    normal weight.
  - On the right, the command's assigned hotkey(s) or the default hotkey if
    no override exists (empty if unbound).
  - A pin indicator for pinned commands.
- The selected row is highlighted; rows are hoverable and clickable.

## Ordering

1. **Pinned commands** appear first, in the user's configured pinned order.
   Pinned commands are still filtered by the query.
2. **All other commands** are sorted alphabetically (locale-aware,
   case-insensitive) by name.
3. **Recent commands** (the up to 100 most recently *executed* command IDs,
   most-recent-first, stored locally per vault/app) are lifted to the top of
   their group while preserving relative order. Pinned commands stay ahead of
   recents.
4. When the query is non-empty, results are ordered by match quality (see
   below), not by pin/recent/alphabetical ordering.

## Filtering and matching

- The query is trimmed and collapsed; matching is case-insensitive.
- Matching is done against the command name (including the category prefix).
- **Staged matching**, using the same matcher as the quick switcher:
  1. Exact contiguous substring match of each whitespace-separated token
     (all tokens required; order-independent).
  2. Fuzzy subsequence match (characters in order, not necessarily adjacent).
  3. If the query has fewer than 3 characters, substring matches always win;
     fuzzy-only matches are not promoted.
- Results are grouped so that: full-token exact matches first, then
  fuzzy-matched candidates, then weaker exact/partial matches. Within each
  group, descending score (start-of-name, contiguous, shorter name rank
  higher).
- Matched character ranges are highlighted in the row's name.
- The list scrolls; the selection stays in view.

## Keyboard behaviour

| Key | Action |
|---|---|
| Type | Filter live |
| `ArrowDown` / `ArrowUp` | Move selection |
| `Enter` | Execute the selected command and close the palette |
| `Esc` | Close the palette, restore previous focus |
| `Tab` | Disabled (does not move focus) |

- Commands that are not applicable to the current context are filtered out
  before ranking.
- Executing the command runs it with the keyboard event as the "last event"
  so `Mod`-modified opens (new tab etc.) behave as the user expects.

## Pinned and recent commands

- **Pin/Unpin** — each row has a context menu (right-click / mobile swipe)
  with "Pin command" / "Unpin command"; and "Go to hotkeys" which opens
  Settings → Hotkeys filtered to that command.
- Pinned list lives in the command palette plugin's settings and is editable
  from Settings → Command palette ("Pinned commands" list with add / remove /
  reorder).
- **Recent commands** are recorded every time a command is executed from the
  palette (not from hotkeys): remove existing id, unshift, trim to 100,
  persist in local storage.
- Recent and pinned state survive restarts.

## Common commands (names as displayed)

The palette exposes all registered commands; names follow the
`Category: Action` convention. Representative defaults:

| Command name | Command id | Default hotkey |
|---|---|---|
| Open quick switcher | `switcher:open` | `Mod+O` |
| Open command palette | `command-palette:open` | `Mod+P` |
| Search in all files | `global-search:open` | `Mod+Shift+F` |
| Find in view | `editor:open-search` | `Mod+F` |
| Find and replace in note | `editor:open-search-replace` | — |
| Toggle bold | `editor:toggle-bold` | `Mod+B` |
| Toggle italic | `editor:toggle-italics` | `Mod+I` |
| Toggle comment | `editor:toggle-comments` | `Mod+/` |
| Delete paragraph | `editor:delete-paragraph` | `Mod+D` |
| Toggle checkbox status | `editor:toggle-checklist-status` | `Mod+L` |
| Insert Markdown link | `editor:insert-link` | `Mod+K` |
| Follow link under cursor | `editor:follow-link` | `Alt+Enter` |
| Open link under cursor in new tab | `editor:open-link-in-new-leaf` | `Mod+Enter` |
| Open link under cursor to the right | `editor:open-link-in-new-split` | `Mod+Alt+Enter` |
| Toggle reading view | `markdown:toggle-preview` | `Mod+E` |
| Toggle source mode | `workspace:toggle-source-mode` | — |
| Save current file | `editor:save-file` | `Mod+S` |
| New note | `file-explorer:new-file` | `Mod+N` |
| New note in new pane | `file-explorer:new-file-in-new-pane` | `Mod+Shift+N` |
| New tab | `workspace:new-tab` | `Mod+T` |
| Close current tab | `workspace:close` | `Mod+W` |
| Undo close tab | `workspace:reopen-closed-tab` | `Mod+Shift+T` |
| Rename file | `workspace:edit-file-title` | `F2` |
| Open settings | `app:open-settings` | `Mod+,` |
| Open help | `app:open-help` | `F1` |
| Navigate back | `app:go-back` | `Mod+Alt+Left` |
| Navigate forward | `app:go-forward` | `Mod+Alt+Right` |
| Graph view | `graph:open` | `Mod+G` |
| Add file property | `markdown:add-metadata-property` | `Mod+;` |
| Copy current file path | `workspace:copy-path` | — |
| Toggle left sidebar | `app:toggle-left-sidebar` | — |
| Toggle right sidebar | `app:toggle-right-sidebar` | — |
| Split right / down | `workspace:split-vertical` / `-horizontal` | — |
| Export to PDF... | `workspace:export-pdf` | — |

(Exact category labels come from the command's section, e.g. "Editor",
"Workspace", "File explorer", "App".)

## Focus and dismissal

- Focus stays in the search input while navigating rows.
- `Escape` closes the palette; if the command menu/sub-menu is open, it closes
  only the sub-menu first.
- Clicking the backdrop dismisses the palette.
- After executing a command the palette closes first, then the command runs;
  focus ends up wherever the command puts it (editor, new modal, etc.).
- If a command opens another modal (e.g. settings), the palette closes and
  the new modal takes focus.
