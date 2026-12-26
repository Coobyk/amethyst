# 10 — Dialogs, Menus, Notices, and Drag

Behavioural spec for Obsidian 1.16.2's modal dialogs, context menus,
toasts/notices, and drag-and-drop interactions.

## Modal dialogs

### Common chrome

- A modal is a centered panel over a dimmed backdrop. It has a title bar,
  body content, and an action/button row at the bottom.
- The top-right corner has a close (`×`) control; `Escape` also closes it.
- Focus is trapped inside the modal while it is open; `Tab` cycles through
  its controls.
- Closing restores focus to the element that opened the modal.
- The backdrop is usually click-to-dismiss for lightweight dialogs, and
  non-dismissing for explicit confirmation dialogs.
- Modal buttons read "Cancel" + an action verb ("Create", "Delete", "Save",
  "Rename", "Confirm").
- Long content scrolls within the modal body.
- Modals can be stacked (e.g. "Update links" after a rename, "Download
  attachments" confirmation).

### Confirm dialog

Used for destructive or irreversible actions (delete file/folder, delete
property, merge property).

- Title: **Delete file** / **Delete folder**.
- Body text: the file name plus what will happen depending on trash setting:
  - "Move to system trash" (default when system trash is available)
  - "Move to vault trash"
  - "Permanently delete" (warning style) when trash option is "none".
- If the folder is non-empty, extra warning lines explain child deletion.
- If other files have backlinks, a warning notes the number of links that
  will be affected.
- Buttons: **Cancel** and a destructive **Delete**.
- A **"Don't ask again"** checkbox (desktop) disables the confirmation for
  future deletions (`promptDelete` setting). Default is to ask.
- Deleting by confirmation only proceeds after the accept button is chosen;
  cancelling leaves all files untouched.

### Rename dialog

- Triggered by `F2`, context-menu Rename, or clicking the inline title.
- Presents a text field pre-filled with the full path relative to the vault
  root (path + base name), selectable as a whole for immediate retyping.
- `Enter` confirms; `Escape` cancels.
- The name is validated against forbidden characters (`\ / : * ? " < > |` on
  most platforms) and reserved names; invalid names show an inline error and
  are refused.
- Renaming a folder renames its contents' paths; renaming a Markdown note
  keeps the `.md` extension.
- After renaming, Obsidian offers to update internal links to the renamed
  file (always / just once / don't update), unless the "Always update
  internal links" setting skips the prompt.

### New note / new folder

- `Mod+N` creates `Untitled` (or "Untitled 1", "Untitled 2", … if taken) and
  opens it in the current tab with the inline title focused and its text
  selected, so the user can immediately type the name.
- New folders similarly start as `Untitled` in the file explorer and go
  straight into inline rename.
- `Mod+Shift+N` creates the note in a new pane.

### Settings modal

- A large modal (or its own window if "Open settings in new window" is on).
- Left sidebar lists categories: **Editor**, **Files and links**,
  **Appearance**, **Hotkeys**, **Core plugins**, **Community plugins**,
  **About**, plus any plugin-provided tabs (e.g. **Command palette**,
  **Quick switcher**, **Graph view**).
- Selecting a category shows its settings on the right; the current category
  is highlighted.
- Each setting row has a label, optional description, and a control (toggle,
  dropdown, slider, text field, list editor).
- A settings search box filters rows across categories ("Search settings").
- Some settings are opened directly from a command/context: "Go to hotkeys"
  opens Settings → Hotkeys filtered to a command name.
- `Escape`/close returns to the previous view.

### Other modals

- **Link/heading pickers**, **file pickers**, **folder pickers**, **prompt
  dialogs** (single-line text input + OK/Cancel).
- **PDF export** dialog: page size, include file-name title, landscape,
  margin, downscale percent, buttons Export/Cancel.
- **Download attachments** modal with a checkable gallery of images.
- **Open vault / manage vaults** window.

## Context menus

### Behaviour

- Opened by right-click (desktop) or long-press / swipe (mobile).
- Appear anchored at the pointer (or the triggering element on keyboard
  invocation).
- Dismissed by clicking elsewhere, pressing `Escape`, or choosing an item.
- Items are separated into labelled **sections**; an empty section collapses
  and adjacent sections merge with a single divider.
- Item anatomy: optional icon, title, optional hotkey hint, optional
  submenu arrow, optional checked state, optional destructive (warning)
  styling.
- Submenus open to the right (or left near the screen edge) on hover/click.
- Disabled rows are greyed; unavailable plugin items are hidden.
- Keyboard: `ArrowUp`/`ArrowDown` move, `Enter` selects, `ArrowRight` opens a
  submenu, `ArrowLeft` closes it.

### Section order (file/folder menu)

1. **title** — file/folder name as a non-clickable label (mobile).
2. **open** — Open in new tab, Open to the right, Open in new window
   (desktop; Open on mobile).
3. **action** — Rename, Move file to…, Duplicate / Make a copy, New note,
   New folder (on folders), etc.
4. **view** — view-specific items.
5. **info** — Copy path, Copy full path, Copy Obsidian URL, Copy vault path.
6. **system** — Open with default app, Show in folder / Show in Finder
   (desktop).
7. **danger** — Delete (warning styling).

### Common file/folder menu items

- Open in new tab, Open to the right, Open in new window.
- Rename (`F2`).
- Move file to… / Move folder to… (folder picker).
- Delete (trash).
- New note, New folder (folder).
- Copy path / Copy full path / Copy Obsidian URL / Copy vault path.
- Duplicate / Make a copy.
- Open with default app / Show in system file manager.
- Plugin-contributed entries (e.g. "Reveal in graph", "Open in local graph",
  "Search in folder").

### Tab menu

- Close, Close others, Close tabs to the right, Close all.
- New tab, New window, Split right, Split down.
- Pin / Unpin, Move to new window, Stack/unstack tabs, Move to new tab
  group (tab grouping).
- Rename, Copy path, Copy Obsidian URL.
- Toggle reading view / source mode.

### Editor context menu

- Cut, Copy, Paste, Paste as plain text, Select all.
- Formatting items (bold/italic/etc. state-aware).
- "Rename heading" when the caret is on a heading; "Rename block id" when on
  a block id.
- Link items: Open link, Open in new tab, Edit link, Copy link, Remove.
- Spellcheck suggestions.
- "Find in note", "Toggle source mode", "Toggle reading view".

## Toasts / notices

- **Notice** = small transient message card, stacked in the bottom-right
  corner of the window on desktop (bottom center/top on mobile).
- Default auto-dismiss after a few seconds (~4–8 s); can be pinned open
  (no auto-hide) for critical messages.
- Optional inline action button (call-to-action) on the card, e.g.
  "Open settings" after a trash failure.
- Success notices may use a success accent; errors use error styling.
- Common notices: "Copied" (when copying a path/link), file moved to trash,
  failed to move to system trash, "No attachments found", "Updated links",
  plugin load failure, "You currently have no vault open".
- Notices stack vertically; newest is at the bottom; clicking dismisses
  (when dismissible); they never steal keyboard focus.
- A progress notice (e.g. "Indexing…") uses an inline progress element.
- The status bar (if shown) carries the note's word count / reading time and
  view state, separate from notices.

## Drag and drop

### Files in the file explorer

- Dragging a file or folder row shows a translucent drag ghost; the source
  row gets a dragging style.
- Hovering a folder target highlights it (drop-over style); dropping moves
  the item(s) into that folder (or into the vault root when dropped on empty
  explorer space).
- Dropping on a note (not a folder) is accepted where appropriate (e.g.
  inserts a link) or rejected.
- Multi-selection can be dragged as a group ("Move items").
- A drag does **not** prompt for confirmation; file moves update internal
  links respecting the user's "always update internal links" preference.
- Invalid moves (folder into itself/descendant) are refused.

### Dragging files into an editor

- Dragging a file from the explorer (or Finder/Explorer) into an editor
  inserts a Markdown link at the drop position (wikilink or Markdown link per
  settings); dropping onto a folder creates it there.
- Modifier keys during drop pick the link style / copy vs move semantics.
- Dropping an image inserts an embed.

### Tabs and panes

- Dragging a tab reorders tabs within its tab group (drop indicator line).
- Dragging a tab onto another tab group (split pane, sidebar) moves the tab
  there; dragging into the sidebar moves it into the sidebar.
- Dropping a tab onto the center of a pane moves it; dropping on the pane
  edge splits.
- Dragging a tab onto another window moves it there (desktop multi-window).
- Tab groups themselves can be rearranged.

### Text and links

- Dragging selected editor text moves or copies text (copy while holding
  `Mod`/`Alt` per platform conventions).
- Dragging a link from the editor or from a hover preview creates a link in
  a drop target.
- Dropping text/URLs onto the editor inserts them at the drop point.

### Drop feedback

- While a drag is active, valid drop targets show a highlight
  ("is-being-dragged-over") and the cursor reflects the operation
  (`move`, `copy`, or `link`).
- Releasing over an invalid target cancels the drag with no change.
