# 11 — Search View

Behavioural spec for Obsidian 1.16.2's global search view (the "Search in all
files" tab).

## Opening and layout

- Open with `Mod+Shift+F` ("Search in all files"), or the left-ribbon search
  icon. Opens (or reuses) a `search` view in the workspace.
- The view contains, top to bottom:
  1. **Search row** — a text input with placeholder `Search...` (or
     `Search in folder` when scoped to a folder). The input has a clear
     button and an inline **match case** toggle.
  2. **Search options bar** — action buttons for: Match case, Collapse
     results, Show more context, Explain search terms, and a **sort** drop-
     down (Relevance default, plus alphabetical A→Z / Z→A, modified
     new→old / old→new, created new→old / old→new).
  3. **Result count row** — shows `N results` (count of matches) with a
     more-options menu ("Copy search results…").
  4. **Explain panel** (hidden unless toggled) — shows the parsed query as a
     human-readable list of conditions.
  5. **Result list** — grouped, collapsible tree of results.
- Typing triggers a live, debounced search; `Enter` forces a search on demand
  (touch always uses Enter).
- Recent queries (up to 20, most recent first) are suggested below the input
  when it is focused.
- Query, options, collapse state, context and sort order are persisted with
  the view state.

## Query syntax

The query language is case-insensitive by default (toggle "Match case" to
make it sensitive).

### Text matching

| Syntax | Meaning |
|---|---|
| `word` | Match the word anywhere in note content (tokenized on spaces, all terms required) |
| `"exact phrase"` | Match the literal phrase; `\"` escapes quotes |
| `/regex/` | Regular expression; `/` inside is escaped as `\/` |
| `-term` | Negation — exclude matches containing the term/phrase/regex |
| `term1 term2` | Implicit AND of both terms (all must appear) |
| `a OR b` | Either `a` or `b` (uppercase `OR` only) |
| `( ... )` | Grouping for precedence |
| `term:` / `term:` | Operator prefix (see below) |

Bare terms match **content** by default. `path:` and `file:` operators
narrow where the term must appear. Quoted phrases are not split on spaces.

### Operators

| Operator | Meaning | Example |
|---|---|---|
| `path:` | Match substring of the file's path (folder + name) | `path:daily/2024` |
| `file:` | Match substring of the file name only | `file:meeting` |
| `content:` | Force a content-only match | `content:budget` |
| `tag:` | Match a tag (with or without `#`, includes nested tags) | `tag:#work` or `tag:work` |
| `line:` | Match terms that fall on the same line | `line:(foo bar)` |
| `block:` | Match terms within the same block/paragraph | `block:(alpha beta)` |
| `section:` | Match terms within the same heading section | `section:(intro summary)` |
| `[prop]` | File has property `prop` (any value) | `[status]` |
| `[prop: value]` | Property equals value | `[status: done]` |
| `task:` / `task:todo` / `task:done` | Match todo or completed task text | `task:todo call` |
| `file:` + `path:file` | Match text | `file:notes path:personal` |
| `>`, `<` | Numeric comparisons for property values | `[priority: >2]` |
| `TRUE` / `FALSE` | Boolean property value match | `[done: TRUE]` |
| `EMPTY` | Property is empty | `[due: EMPTY]` |

- Terms can be combined: operators apply to the following term or group;
  multiple operators AND together.
- Parentheses apply after `line:`, `block:`, `section:`, `tag:`, etc. (e.g.
  `section:(overview status)`).
- Unknown/failed parses show the search info panel with an error and produce
  no results.
- `-` before an operator negates the whole condition (`-[status: done]`).
- Booleans can be grouped: `(foo OR bar) -baz`.

## Result list

### Grouping

- Results are grouped **per file**: a collapsible file header row followed by
  one or more match rows.
- File header row shows:
  - a collapse/expand triangle (only when there are matches),
  - the matched file name (or full path when "Show path" is on; the base name
    is used for Markdown notes, full name for attachments),
  - matched characters highlighted in the name,
  - a badge with the number of matches in that file ("flair").
- Hovering a file header highlights it; clicking opens the file at the first
  match; dragging the header drags the file (to move or to insert a link).
- Right-clicking the file header opens the normal file menu; right-clicking
  its matches offers "Show more context" style actions.

### Match rows

- Each match row shows a one-line excerpt around the matched text, with the
  matched substring(s) highlighted.
- Default context is a short window around the match; "Show more context"
  expands the excerpt to include the surrounding block (larger window).
- A result can expand to show "more matches" within a long block (collapsed
  by default) via a "… and N more matches" row / Show more before / Show more
  after.
- Property matches show the property name/value lines with the matching
  part highlighted.
- Canvas matches are listed per text node.
- Clicking a match row opens the note and scrolls to that match (and selects
  it); `Mod+Enter` opens in a new tab; `Alt+Enter` opens in a new tab on
  some platforms.
- The opened match is highlighted in the editor with the search-match
  highlight style.

### Result count and copy

- The count row reports total matches across all files as `N results`.
- Its more-options menu has "Copy search results…" which opens a dialog to
  copy results in a chosen format (list style, prefix, path/link options).
- "No matches found." appears when the search returns nothing.

## Sorting

- **Relevance** (default) — scores by match quality/recency and filename
  match priority.
- **Alphabetical** (A→Z / Z→A) — by file name/basename.
- **Modified new→old / old→new** — by file modification time.
- **Created new→old / old→new** — by file creation time.
- Changing the sort re-orders the per-file groups without re-querying.
- Sort order is remembered per search view.

## Collapse / expand

- **Collapse all** toggle in the options bar collapses (or expands) every
  file group; the toggle reflects current state.
- Per-file: clicking the triangle (or `ArrowLeft` on the focused file row)
  collapses that file's matches; `ArrowRight` expands.
- Collapsing a file does not clear the query or the match count.
- Focused match rows: `ArrowLeft` collapses the parent group (or moves
  focus to the enclosing collapsed item); `ArrowRight` expands it.
- `Shift+ArrowDown`/`Shift+ArrowUp` reveal more matches after/before within
  the focused block.
- Collapse states are saved in the view state so reopening restores them.

## Keyboard behaviour

| Context | Key | Action |
|---|---|---|
| Search input | Type | Live filter (debounced) |
| Search input | `Enter` | Run search / refresh results |
| Search input | `ArrowUp`/`ArrowDown` | (via suggestion list) history |
| Result list | `ArrowUp`/`ArrowDown` | Move focused row |
| Result list | `Enter` | Open focused file/match |
| Result list | `Mod+Enter` | Open in new tab |
| Result list | `ArrowLeft` | Collapse group / go to parent |
| Result list | `ArrowRight` | Expand group |
| Result list | `Shift+ArrowUp/Down` | Show more matches around |
| Anywhere | `Escape` | Close suggestion/popover; clear focus mode |

- Focused row is visually highlighted and kept in the viewport.
- Typing in the input does not lose the focused result row (focused row is
  cleared on query change).
- The search view does not steal global shortcuts: `Mod+F` still opens the
  in-note find bar when an editor has focus.

## Explain search terms

- The "Explain search terms" toggle shows a panel listing how the query was
  parsed: each condition with its label (e.g. "Match text: …", "Contains
  exact text: …", "Matches regex: …", "Excluding: …", "Match file name: …",
  "Match file path: …", "Match tag: …", "Match line: …", "Match block: …",
  "Match section: …", "Match task: …", "Greater than / Less than", "Is
  true / false / empty", "Contains property: …", "Match all of", "Match any
  of").
- Toggling it changes the search-info panel only; the result list stays.
