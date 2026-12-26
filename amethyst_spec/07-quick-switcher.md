# 07 — Quick Switcher

Behavioural spec for the "Quick switcher" (a.k.a. Switcher) modal, modelled on
Obsidian 1.16.2.

## Purpose and opening

- "Quick switcher" is a core plugin (id `switcher`, default enabled).
- Opens as a modal dialog over the workspace, anchored at the top center.
- Default hotkey: `Mod+O`.
- Also reachable from the ribbon (magnifier icon), the left sidebar, the
  empty-tab "Go to file" affordance, and the mobile navbar.
- It is a suggestion-style modal: an input sits at the top, the result list
  scrolls below, a row of shortcut hints sits at the bottom.
- The input receives focus immediately on open; previously typed text is
  selected so typing replaces it.
- Closing (Esc, click outside, open a result) returns focus to the note.
- There is a separate command "Search current file menu" (`Mod+Shift+\`) that
  opens the current file's context menu through the same switcher UI, and a
  `> ` prefix style search of the menu on desktop (see below).

## Layout

```
┌───────────────────────────────────────────────┐
│ [ Find or create a note...                   ] │  ← search input
├───────────────────────────────────────────────┤
│ ▸ [icon] Note name            (matching chars) │  ← result rows
│ ▸ [icon] Another note        /path/to/note.md  │
│ ...                                            │
├───────────────────────────────────────────────┤
│ ↵ open · ⌘↵ new tab · ⌘⌥↵ right · ⇧↵ create   │  ← shortcut hints
└───────────────────────────────────────────────┘
```

- Placeholder text: `Find or create a note...`.
- Empty state when the vault has no notes / no matches: `No notes found.
  Enter to create a new one.`
- Rows are compact single-line list items with a leading icon, the file name
  (basename without `.md` for Markdown notes), and optional secondary info
  (parent path or alias context).
- The currently selected row is highlighted; the highlight follows the
  caret / arrow keys, never the mouse until hovered.
- Mouse hover selects; clicking a row opens it.
- Long lists are scrolled and the selection is kept in view.

## What the list contains

Eligible results depend on the switcher settings:

| Setting | Default | Effect |
|---|---|---|
| Show existing only | off | off also surfaces links to not-yet-created files |
| Show attachments | on | include images, PDFs, audio, video, etc. |
| Show all file types | off | when on, also list unopenable files (opened by OS) |

Result kinds (in addition to plain files):

1. **Files** — Markdown notes, canvases, bases, attachments.
2. **Aliases** — every frontmatter `aliases` entry, shown with the alias as
   the primary label and the parent note as secondary; selecting opens the
   note. Marked with a forward-arrow icon and "Alias" tooltip.
3. **Unresolved links** — link targets referenced by existing notes but not
   present yet, shown with a "create" icon. Selecting one creates the note.
4. **Bookmarks** — bookmarked files, folders, searches, graphs, URLs, and
   groups; shown with a bookmark icon.

Files filtered out of the normal list (e.g. via user ignore filters) are
still matchable but pushed down by a small score penalty so visible files
rank first.

## Ordering and matching

### Empty query

- Shows **recently opened files**, newest first (the app keeps a most-recently
  used file list, including Markdown, attachments, and images according to
  settings).
- Ignored/invalid entries are filtered out.
- No fuzzy matching is done; order is purely recency.

### Non-empty query

Matching is case-insensitive and accent-insensitive (accents normalized when
comparing).

1. **Token matching** — the query is split on whitespace into tokens; every
   token must match somewhere in the candidate (order of tokens is not
   required to follow the candidate text). A candidate matches when all
   tokens are found. Contiguous substring matches rank higher than
   scattered ones.
2. **Fuzzy fallback** — if strict token matching fails, a fuzzy subsequence
   match (characters in order, not necessarily adjacent) is attempted.
3. **Scoring** prefers matches that are nearer the start of the name, shorter
   overall candidates, and contiguous runs; multiple tokens beat a single
   run.
4. **Tie-breaking**: results are sorted by descending score; equal scores
   keep deterministic order (e.g. alphabetical from the vault index).

Matched character ranges are rendered as coloured `highlight` spans in the
row label. For aliases, the matched characters are highlighted in the alias
text.

### Result cap

- At most ~20 suggestions are shown when filtering (a modal limit), so the
  list stays fast. (The underlying file chooser uses a larger cap for other
  pickers.)

## Keyboard behaviour

| Key | Action |
|---|---|
| Type | Filter live as you type |
| `ArrowDown` / `ArrowUp` | Move selection |
| `Enter` | Open the selected result in the current tab |
| `Mod+Enter` | Open the selected result in a new tab |
| `Mod+Alt+Enter` | Open the selected result to the right (split) |
| `Shift+Enter` | Create a new note from the typed text (same as the create row) |
| `Tab` | If a result is selected, complete the input with its full path (adds `/` if a folder prefix) |
| `Esc` | Close the switcher, restore focus |
| `Alt+Arrow`/`Arrow` (desktop, when menu search active) | Move into "search file menu" mode |

- Default keymap: `Enter` confirm, `Mod+Enter` new tab, `Mod+Alt+Enter`
  split, `Shift+Enter` create, `Tab` complete path, `Mod+Shift+\` opens the
  current file's menu search.
- The input never submits on IME composition in progress.

## Creating a new note

- Typing a name that does not match an existing note shows an extra
  **create** row at the bottom (the unresolved-link row with a plus icon and
  "Not created yet, select to create" tooltip). The row's label is the typed
  text.
- With no matches at all the empty state says "No notes found. Enter to
  create a new one." and the create row is the sole selection.
- Confirming the create row (Enter, Shift+Enter, or clicking it):
  - Strips the `.md` extension if the user typed one; a typed path with `/`
    creates the note inside that folder (creating folders as needed).
  - Creates the Markdown file in the configured new-note location, then opens
    it in the current tab.
  - If the typed text matches an existing file's path, it just opens that
    file instead of creating a duplicate.
- Creating is disabled in contexts where the switcher is used purely as a
  picker (e.g. embed/file-picker modals), but allowed for the main quick
  switcher.

## Right-click / context menu in the switcher

- Right-click (or desktop `→` then menu search) opens the normal file context
  menu for the selected row: open in new tab/right/window, rename, delete,
  duplicate/make copy, copy path, and plugin-contributed items.
- A "Back to files" affordance returns to the file result list while
  preserving the typed query and scroll position.
- The menu includes a search sub-mode so `→` searches the file's menu items
  using the same fuzzy matcher.

## Focus and dismissal

- Focus lives in the search input; arrow keys are captured by the modal.
- Typing is never lost when the list is empty.
- `Escape` closes the modal (unless a sub-menu is open, in which case it
  closes the sub-menu first).
- Clicking the dimmed backdrop closes the switcher.
- After opening a result, the chosen note becomes the active leaf and the
  editor receives focus.
