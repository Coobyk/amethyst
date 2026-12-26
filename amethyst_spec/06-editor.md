# 06 — Editor (Live Preview)

Behavioural spec for the note-editing view, modelled on Obsidian 1.16.2.
This is the "editing mode" users land in by default when a note is opened.

## Modes

- **Editing — Live Preview** (default). A hybrid Markdown editor: most of the
  document looks rendered, while the line(s) holding the cursor show raw
  Markdown syntax.
- **Editing — Source mode**. All Markdown syntax is always visible; no
  rendering. Selected via Settings → Editor → "Default editing mode".
- **Reading view**. Read-only rendered document. Toggled with `Mod+E`
  ("Toggle reading view" / "Toggle editing/reading view").

The editor always opens in the user's configured editing mode; `Mod+E` is a
binary toggle between editing and reading view. Settings that affect the
editing surface default to: live preview on, readable line length on, line
numbers off, indent guides on, fold heading on, fold indent on, auto-pair
brackets on, auto-pair Markdown on, smart indent list on, spellcheck on,
Vim mode off, tab size 4, tabs (not spaces).

## Page order

Inside a note leaf, from top to bottom:

1. **Inline title** — the file name, editable in place (hidden if
   Settings → Editor → "Show inline title" is off).
2. **Properties block** — rendered YAML frontmatter (hidden if
   Settings → Editor → "Properties in document" is set to hidden).
3. **Document body** — the Markdown editing surface.

## Inline title

- Displays the file's base name (no `.md`) in large text at the top of the note.
- It is a live text field: click into it, type, press `Enter` (or blur) to
  rename the file. `Escape` cancels the edit.
- Renaming updates the file name on disk and all references that Obsidian
  normally rewrites (respecting the "Always update internal links" setting).
- When a new note is created (`Mod+N`), the title text is focused and
  selected so the user can type the name immediately.
- `F2` also starts renaming the current file, using the same title field.

## Properties

- The leading `--- ... ---` YAML frontmatter block renders as a labelled
  property list, not as raw text.
- Each property row: key label on the left, value on the right, with a type
  icon (text, number, checkbox, date, tags, list, etc.). Types can be set
  from the row context menu.
- A collapse triangle hides/shows the whole properties block; a "Add file
  property" affordance adds a new row.
- Common keys render specially: `tags` as tag pills, `aliases` as a list,
  `cssclasses` as a list; multi-value properties show multiple value chips.
- Editing a property value writes back to the frontmatter.
- If the frontmatter is malformed, the block shows an "Invalid properties"
  state instead of hiding data.
- The block disappears when the note has zero properties.

## Per-line rendering model (Live Preview)

Live Preview is line-oriented:

- The **active line** (the line containing the caret or selection) is
  *unfolded*: Markdown syntax characters are shown literally
  (`**bold**`, `[[Note|alias]]`, `- item`, `> quote`, `$x$`).
- Every **non-active line** is *rendered*: syntax markers are hidden and the
  result is styled (bold text is bold, links are links, bullets are bullets).
- Moving the caret onto a line reveals its syntax; moving away re-renders it.
- A selection that spans several lines reveals the raw syntax for all of
  those lines.
- Rendering can span lines only for block constructs (fenced code, tables,
  multi-line math). Their syntax is revealed while the caret is inside them.

| Construct | Collapsed (no caret) | Active line (caret present) |
|---|---|---|
| `**bold**` | bold text | `**bold**` displayed, text still bold |
| `*italic*` / `_italic_` | italic text | markers shown |
| `~~strike~~` | strikethrough text | markers shown |
| `==highlight==` | highlighted text | markers shown |
| `` `code` `` | inline code chip | backticks shown |
| `# Heading` | sized heading | `#` shown, heading size kept |
| `- item` / `1. item` | bullet / number | list marker shown |
| `- [ ] item` | checkbox + label | source shown |
| `> quote` | blockquote bar | `>` shown |
| `> [!note]` | rendered callout box | callout source line shown |
| `[[Note\|alias]]` | link text (alias) | full link source shown |
| `[label](url)` | link text | full Markdown link shown |
| `$x^2$` | rendered math | `$...$` source shown |
| ```` ```lang ```` | rendered code block | fence lines shown |
| `---` (alone) | horizontal rule | `---` source shown |
| Pipe table | rendered table grid | raw pipe source shown |
| `![[img.png]]` | embedded image | embed source shown |

Untouched lines keep their rendered form; only the line(s) with the caret
flip to source.

## Headings

Markdown ATX headings (`#` through `######`) render at these default sizes
relative to body text, with a matching weight:

| Level | Size | Weight |
|---|---|---|
| H1 | 1.618em | 700 |
| H2 | 1.462em | 600 (variable 680) |
| H3 | 1.318em | 600 (variable 660) |
| H4 | 1.188em | 600 (variable 640) |
| H5 | 1.076em | 600 (variable 620) |
| H6 | 1.0em | 600 |

- The heading line keeps its size even while the `#` markers are revealed on
  the active line.
- Heading levels can also be set from the command palette ("Set as heading N",
  "Remove heading") which replace the leading `#` run.

## Inline formatting and links

- **Bold, italic, strikethrough, highlight, inline code** render inline when
  the line is not active; markers return on the active line.
- **Internal links** (`[[path]]`, `[[path|alias]]`, `[[path#heading]]`):
  rendered with alias or path text; resolved links get link styling, resolved
  targets to missing notes get the "unresolved" styling.
  - `Ctrl/Cmd+click` follows the link (plain click on the visible text places
    the caret inside the link source in Live Preview).
  - The link's context menu offers "Open in new tab", "Open to the right",
    "Open in new window", "Copy link", "Edit link".
- **External links** `[label](url)` render as label; `Ctrl/Cmd+click` opens
  the OS browser.
- **Markdown links vs wikilinks**: controlled by the "Use [[Wikilinks]]"
  setting.
- **Tags** (`#tag`) render as rounded tag pills in the reading view; in Live
  Preview they are styled inline.
- **Footnotes** `[^id]` + definition lines render as superscript-style
  markers and a footnote list at the bottom.
- **Images/embeds** `![[file]]`, `![alt](url)` render inline/block with
  resizable handles in Live Preview (drag corner to resize, shows pixel size).
- **Autopair**: typing an opening bracket/quote inserts the closer by default;
  Markdown pairs (`**`, `*`, `_`, `` ` ``) auto-close when auto-pair Markdown
  is on.

## Lists and tasks

- Unordered list markers: `-`, `*`, `+` (rendered as a bullet; bullet color
  and size follow theme variables).
- Ordered list markers: `1.`, `1)`, auto-numbered sequentially when the list
  is edited.
- Nested lists indent visually; indentation guides are drawn when enabled.
- Pressing `Enter` on a list item creates the next item; ordered items
  increment; task items copy the checkbox state.
- Pressing `Enter` on an empty list item ends the list (removes the marker).
- `Tab` indents the item one level; `Shift+Tab` outdents it; `Mod+]` /
  `Mod+[` also indent/outdent.
- **Tasks**: `- [ ]` (unchecked) and `- [x]` / `- [X]` (checked).
  - A rendered checkbox is clickable directly in the editor to toggle it.
  - "Toggle checkbox status" (`Mod+L` on the focused line) toggles it from
    the keyboard; "Cycle bullet/checkbox" rotates bullet → checkbox → done.
  - A completed task's label is visually dimmed.
- List items can be folded; a collapse arrow appears on hover at the marker
  and folds the item's children.
- A list item fold state persists per line.

## Blockquotes and callouts

- `>` at line start renders a blockquote: a vertical accent bar on the left,
  content indented; bars nest for `>>`.
- **Callouts** use `> [!type] optional title`:
  - First line defines the type and optional custom title; omitted title falls
    back to the capitalized type name.
  - The callout box renders an icon and color keyed by type, a collapse
    toggle, and a title line.
  - Collapsible forms: `[!type]+` starts expanded, `[!type]-` starts
    collapsed. Clicking the title toggles collapse.
  - Recognized types (aliases collapse to the same family): note, abstract/
    summary/tldr/alias, info, todo, tip/hint/important, success/check/done,
    question/help/faq, warning/caution/attention, failure/fail/missing,
    danger/error, bug, example, quote/cite.
  - Only the first line inside the callout is rendered as the title; the rest
    is the callout body (itself rendered as Markdown, including nested
    callouts).
- Quotes and callouts are revealed as raw `>` lines when the caret is on them.

## Math

- Inline math: `$...$`. Block math: `$$ ... $$` (single or multi-line).
- Rendered with an internal math typesetter when the caret is not on the
  construct; the active line/block shows the raw delimiters.
- Block math is centered and can be edited inline; errors render in a red
  error state instead of crashing the editor.
- Commands: "Insert math block", "Toggle math" (context menu) wrap or unwrap
  the selection.

## Code

- Inline code renders as a rounded chip with monospace font and subtle
  background.
- Fenced code blocks (``` or ~~~ with an optional language tag) render with
  syntax highlighting, a language label, and a copy button when hovered.
- Indentation inside code blocks is preserved; tabs use the configured tab
  size.
- Indented (4-space) code blocks are also recognized.
- The fence lines are visible when the caret is inside the block.

## Tables

- GFM pipe tables render as a real grid (header row, column alignment from
  the delimiter row) when not active; the raw pipe source is shown on the
  active line so it can be edited.
- Tab moves between cells; Enter on the last row adds a row; the caret can
  be placed by clicking within a cell.

## Cursor, selection and clicking

- A thin vertical caret marks the insertion point.
- Clicking places the caret at the nearest character boundary in the clicked
  line; clicking below the last line places the caret at the end of the
  document.
- Clicking a rendered checkbox toggles it; clicking other rendered elements
  places the caret in the underlying source.
- `Ctrl/Cmd+click` on a link follows it; `Alt+click` on a link opens it in a
  new tab.
- Selection is standard text selection (drag, `Shift+arrows`, `Mod+A`).
- `Mod+D` deletes the current paragraph; `Mod+Z`/`Mod+Y` undo/redo.
- Multi-cursor: "Add cursor above/below" create additional carets.
- The active line is subtly highlighted by the theme.
- Selection inside a word, double/triple-click word/line selection, follow
  desktop conventions.

## Word wrap and readability

- The editing area **soft-wraps** long lines; there is no horizontal scroll
  for regular Markdown, so a logical line can span several visual rows.
- "Readable line length" (on by default) constrains the text column to about
  700 px, centered in the pane; turning it off lets lines use the full pane
  width.
- "Line numbers" (off by default) shows a gutter with 1-based line numbers.
- "Indent using tabs" (on), tab size 4.
- "Show indentation guides" draws vertical guides for nested lists and
  indented blocks.

## Folding

- Headings and list items get fold arrows on hover/when collapsed; clicking
  collapses the subtree (or the section until the next equal/higher heading).
- `Toggle fold on the current line`, `Fold all headings and lists`,
  `Unfold all`, `Fold more`, `Fold less` exist as commands.

## Find and replace (in-note)

- `Mod+F` opens an in-note find bar; `Mod+H` (mac: `Mod+Alt+F`) opens
  find-and-replace.
- Matches are highlighted; counts are shown; Enter/Shift+Enter move to
  next/previous, Esc closes and restores focus to the editor.
- "Find all" (`Alt+Enter`) selects all matches; "Replace all"
  (`Mod+Alt+Enter`).

## Focus

- Opening/creating a note focuses the editor (or the inline title right
  after `Mod+N`).
- Clicking into the body returns focus to the editing surface.
- Losing focus does not change the mode; the last caret position is retained.
