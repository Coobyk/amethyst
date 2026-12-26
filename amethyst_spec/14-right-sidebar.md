# 14 — Right sidebar

Behavioural specification for the right-sidebar views: **Backlinks**, **Outline**, and **Properties**, based on Obsidian 1.16.2. These are independent sidebar tabs, not sections of a single page.

## 1. Sidebar shell

- The right sidebar is a resizable vertical pane docked to the right edge of the workspace. It can be toggled from the ribbon or the command palette and remembers its width and open tabs across restarts.
- Each view occupies its own tab. A tab strip shows a small icon and short title for the active view, with a close button. Tabs can be closed independently and reopened from the command palette.
- The three core views here are:
  - **Backlinks** — incoming links to the active note.
  - **Outline** — heading table of contents for the active note.
  - **Properties** — YAML frontmatter for the active note (File properties), with a vault-wide All properties variant.
- **Contextual tabs** follow the active note: switching tabs immediately updates Backlinks, Outline, and File properties.
- **Linked tabs** can be created for a specific note (for example “Open backlinks for the current note” or a pinned local graph). A linked tab keeps showing its bound note when another note becomes active and displays a link marker in the tab.
- Each tab should show a useful empty state rather than a blank pane when there is no data. Scrolling and expanded/collapsed group state should be preserved while switching around inside the sidebar.

## 2. Backlinks

### Tab header and sections

- Header text is “Backlinks”, or “Backlinks for <note>” when the tab is linked to a specific note.
- A search icon toggles an inline filter field. Applying a filter limits which mentions are shown; the filter has a clear button and supports the normal vault search syntax where practical.
- The body contains two collapsible sections:
  1. **Linked mentions** — explicit internal links pointing at the active note.
  2. **Unlinked mentions** — plain-text occurrences of the active note’s name or aliases that are not yet links.

### Linked mentions

- Results are grouped by source file. The source file row shows the note name (and path when useful) and a count of mentions in that file.
- Expanding a source file reveals each mention as a short context snippet. The linked text is highlighted inside the snippet.
- Clicking a mention opens the source file and scrolls to the matching line, heading, or block. Mod-click opens it in a new tab or split using normal link-navigation rules.
- Hovering a mention shows a page preview when page preview is enabled.
- The section header shows the number of matching mentions. If there are none, show “No backlinks found.” under the section.
- A mention includes both direct links (`[[Note]]`, `[[Note|alias]]`, Markdown links) and embeds that resolve to the note.
- Links from text-only canvas cards are not counted as backlinks because those cards are not files in the link index.

### Unlinked mentions

- Unlinked mentions search note bodies for the active note’s title and every alias defined in its `aliases` property, without a link around the text.
- Each result shows the source note and a context snippet with the matching phrase highlighted. A small **Link** button turns the occurrence into an internal link using the note name and, when the match was an alias, the alias as display text.
- The same control also lets the user jump to the source note.
- Unlinked mentions respect the vault’s excluded-files patterns. Files hidden by exclusions are omitted.
- The section should explain when there are no matches: “No unlinked mentions found.”

### Backlinks options and refresh

- The Backlinks options menu can include:
  - Collapse results (expand/collapse all source files, or keep each result collapsed),
  - Show more context (truncated snippet versus the full paragraph),
  - Change sort order,
  - Show search filter.
- Backlinks update after a note is edited, renamed, or deleted, and when the active note changes. A deleted source note’s mentions disappear; a renamed source note updates its displayed name and continues to resolve.
- If a note is renamed, links are updated according to the vault’s rename rules; backlinks must re-resolve rather than staying attached to the old path.
- Backlinks can also be shown at the bottom of a note through the corresponding command or plugin option. That inline block follows the same linked/unlinked grouping and interactions.

## 3. Outline

- Header text is “Outline of <note>” or simply “Outline”.
- The view lists the headings of the active Markdown note in document order. It does not list frontmatter, paragraphs, list items, or block IDs.
- Heading levels H1–H6 are represented by indentation and hierarchy. A heading becomes a parent of following headings with a greater level, giving a collapsible tree. Headings with no children are leaf rows.
- Each row displays the heading text. Heading text should be stripped of Markdown formatting for readability.
- Clicking a row scrolls the editor or reading view to that heading and places the cursor/selection at the heading. The target row becomes highlighted as the current section.
- As the note is scrolled, the current heading highlight follows the section under the cursor or nearest the top of the viewport.
- An “Auto-scroll to current section” option keeps the active outline row visible by scrolling the outline pane.
- Dragging a heading row reorders that heading and its entire section within the note when the drag completes; this should be undoable through the normal editor history.
- Inline note changes update the outline after a short debounce. A note with no headings shows “No headings found.”
- Non-Markdown files (canvas, PDF, image, audio, video) have no outline content. Canonical files that do not expose a heading model should show the same empty state.

## 4. Properties

Obsidian exposes two views that share the same property model:

- **File properties** — the metadata for the active note.
- **All properties** — a vault-wide list of every property key and type.

### 4.1 File properties

- Header text is “File properties”, or “File properties for <note>” for a linked tab.
- The body lists each top-level YAML frontmatter key in file order. For each key, show the property name, a type icon/indicator, and an editable value.
- Supported value kinds:
  - Text — single-line text, including URLs and quoted internal links.
  - List — multiple values shown as chips/rows; add and remove individual values.
  - Number — numeric editor with validation.
  - Checkbox — true/false toggle.
  - Date — date picker, stored as `YYYY-MM-DD`.
  - Date & time — date-time picker, stored as ISO-like local date-time.
  - Tags — token list for the reserved `tags` key, rendered with `#` chips.
  - Aliases — list for the reserved `aliases` key.
- Clicking a value opens the inline editor. Pressing Enter commits; Escape cancels. Checkbox changes commit immediately. List chips have a remove button and an add field.
- The type icon opens a menu to change the property type. The choice is global for that property name, so all notes using the key adopt the same display type. Show a confirmation if changing the type would alter existing data.
- Property names can be edited inline. Empty names and duplicate names within the same note are rejected. Property names are case-sensitive for display but should be treated sensibly when checking duplicates.
- A trash/remove action deletes the property from the note and from the YAML frontmatter.
- An **Add property** action appends a new key/value row. The name field offers existing vault property names as suggestions and lets a new name be typed.
- Values are serialized back to the YAML frontmatter block at the top of the file. Editing properties must not overwrite the note body. Links inside property values must be quoted when serialized. Lists must remain YAML lists.
- Nested YAML objects are not rendered as editable properties; show them as unsupported or source-only. Markdown formatting is not rendered inside property values.
- Invalid or unparsable frontmatter shows an “Invalid properties” state and an option to view/edit the source, rather than silently dropping data.
- No properties shows “No properties found.”
- Updates are live: changing a property in the note’s source or Properties view updates the other, and writes are debounced so typing does not corrupt YAML.

### 4.2 All properties

- Lists every property key used anywhere in the vault, with its global type icon and a count of files using it.
- Sorting options: name A→Z, name Z→A, frequency high→low, frequency low→high. The chosen sort is remembered.
- Clicking a property opens Search with a property query pre-filled for that key.
- Right-clicking a property offers a vault-wide rename. Renaming merges into an existing key after showing a warning and explaining how conflicts are handled (merge values or prefer the old value). The operation reports how many notes changed.
- Collapse all / Expand all support large vaults.
- Global renames update every indexed occurrence of the key across the vault, subject to the same exclusion rules used by Search.
- The view updates when files are created, modified, renamed, or deleted.

## 5. Commands, context, and focus

- Commands to open or show the views:
  - Backlinks: Show backlinks; Open backlinks for the current note.
  - Outline: Show outline; Open outline of the current file.
  - Properties view: Show all properties; Show file properties.
- The right-sidebar tab header has a close button. Closing a contextual tab allows it to be reopened through its command; closing a linked tab removes that pinned view.
- Opening a linked Backlinks tab must not replace an existing contextual Backlinks tab silently; it creates a separate tab bound to the chosen note.
- Clicking a row in Backlinks or Outline should not steal keyboard focus from the sidebar unexpectedly; keyboard navigation through rows with Up/Down and activation with Enter is desirable for accessibility.
- All three views must handle rapid note switching without showing stale content from the previous note.

## 6. Acceptance checklist

- Backlinks lists direct backlinks grouped by file with counts, highlights the link text in context, and opens the source at the mention.
- Unlinked mentions detect the note title and aliases, show a Link button, and respect excluded files.
- Outline shows a nested heading tree for the active note, jumps to headings on click, and follows the current section.
- File properties lists YAML keys with typed editors, supports add/edit/remove/type change, and writes back valid YAML without touching the note body.
- All properties lists vault-wide keys with counts and sorting, opens property search, and can rename a property across the vault with a merge warning.
- Every sidebar view has a clear empty/error state and updates live when the active note or vault content changes.
