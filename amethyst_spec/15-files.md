# 15 — Files and folders

Behavioural specification for vault, file-explorer, creation, rename, delete, file-type, and link-resolution behaviour, based on Obsidian 1.16.2. Vault data is plain files on disk; no proprietary container is required.

## 1. Vault model

- A vault is a user-selected directory. Its name is the directory name. Notes, canvases, attachments, and folders are real filesystem entries inside it.
- The vault root cannot be renamed or deleted from inside the app.
- Configuration lives in a hidden `.obsidian` folder inside the vault (or equivalent per-vault config); it is hidden from the file explorer, graph, search, and link suggestions.
- A `.trash` folder, when present, is hidden from normal browsing but remains accessible as the vault-trash destination.
- Dotfiles and dot-folders are hidden by default. Empty folders are still real folders and remain visible in the explorer.
- The explorer and caches update for filesystem changes made outside the app. New/deleted/renamed files trigger a link-index and backlink refresh.
- Display is recursive: the root shows vault-level folders and files, and every folder expands into its children.
- Paths use `/` as the separator even on Windows. Comparisons for duplicate detection and link lookup are case-insensitive; preserve the user’s original casing on disk.

## 2. File explorer

### Tree and controls

- The file explorer is a left-sidebar view with a header toolbar:
  - New note
  - New folder
  - Sort order
  - Auto-reveal active file
  - Expand/collapse all
  - Optional search/filter field
- The tree shows folders first, then files. Folders are sorted by name. Files use the selected sort order:
  - File name A→Z (default)
  - File name Z→A
  - Modified time new→old
  - Modified time old→new
  - Created time old→new
  - Created time new→old
- Folders show a disclosure triangle; collapsed folders hide their children. Collapse state is remembered across refreshes where possible.
- The active note is highlighted. “Auto-reveal active file” scrolls to and expands its ancestor folders. The setting persists per view.
- Clicking a file opens it in the current tab; middle-click or Mod-click uses the usual new-tab behaviour. Clicking a folder toggles it.
- Multi-selection works with Ctrl/Cmd-click for individual items and Shift-click for ranges. Dragging selected items moves them to the target folder; hovering over a collapsed folder during a drag expands it after a short delay (about 0.75 s).
- Dragging a file into a note inserts a link or embed at the drop point. Dragging a file into a Canvas creates a file card.
- File icons reflect the type: note, canvas, image, audio, PDF, generic file, and folder. Markdown files display without the `.md` suffix; all other files show their extension.
- Files outside the recognized types are hidden unless “Show all file types” is enabled. If enabled, they appear and can be linked and opened through the operating system.

### Context menus

- **File**: Open in new tab, Open to the right, Open in new window (desktop), Duplicate, Move file to…, Bookmark… (if bookmarks implemented), Copy path, Open in default app, Reveal in system explorer, Rename…, Delete.
- **Folder**: New note, New folder, New canvas, Duplicate, Move folder to…, Search in folder, Bookmark…, Copy path, Reveal in system explorer, Rename…, Delete.
- Mobile uses the same menu minus desktop-only actions.

## 3. Creating notes and folders

### New note

- Triggers: `Ctrl/Cmd+N`, the New note button in the explorer header, the folder context menu, the command palette, or following an unresolved link.
- Default location setting:
  1. **Vault folder** (default),
  2. **Same folder as current file**, or
  3. **In the folder specified below**.
- Invoking New note from a folder’s context menu always creates inside that folder.
- From the explorer button or `Ctrl/Cmd+N`, create with the temporary name “Untitled” (auto-suffixed if duplicates exist) and enter inline rename mode. Typing a name and pressing Enter confirms; Escape cancels editing while keeping the created file.
- From an unresolved link, the new note takes the link text as its name. If the link contained a folder path, create the missing folder path as needed instead of using the global default location.
- The new note is empty unless a default new-note template is configured, in which case the template is inserted.
- New notes open in the active pane unless the action explicitly asks for a new tab or split.

### New folder

- Triggers: explorer button, folder context menu, or canvas/other plugin menus that create folders.
- Creates a folder under the vault root or the selected folder.
- Starts with the name “Untitled”, auto-suffixed when a sibling already uses that name, and enters inline rename mode.
- Empty folders persist and are shown in the tree.

### New canvas

- Created from the command palette, file explorer folder menu, or the empty-state actions. It uses the canvas default-location setting (vault root, current folder, or specified folder) and the `.canvas` extension.

## 4. Valid names, duplicates, and rename

### Validation

A proposed file or folder name is rejected with an inline error when it is:

- empty after trimming,
- starts with a dot,
- contains a path separator or a character forbidden by the host OS (practically `/`, `\`, `:`, `*`, `?`, `"`, `<`, `>`, `|`, and control characters),
- contains characters that break portable wikilinks when creating/renaming interactively (`#`, `|`, `^`, `:`, `%%`, `[[`, `]]`; the UI should warn or reject these).
- Names are trimmed of leading/trailing whitespace. The extension is preserved when renaming a note’s basename.

### Duplicate handling

- Two files in the **same folder** may not have the same name. Duplicate checks are case-insensitive. The app rejects the operation with “There’s already a file with the same name”.
- The same basename may exist in **different folders**. Quick switcher, link suggestions, and file menus must show enough path context to distinguish them.
- When an operation creates a derived name (duplicate file, pasted attachment, auto-created “Untitled”), automatically generate a unique sibling: `Name 1`, `Name 2`, … before the extension. Do not overwrite the existing file.
- A case-only rename (e.g. `note.md` → `Note.md`) is allowed and updates the displayed path.

### Rename and move

- Rename triggers: `F2`, clicking the note title in the editor header, the tab context menu, the explorer context menu, or inline rename.
- For mobile/desktop speed, inline rename shows a text field pre-filled with the basename (not extension). A modal rename dialog is used where inline editing is unavailable.
- Submitting a valid unchanged name does nothing. Submitting an invalid or duplicate name keeps the editor open and shows the error.
- Move uses drag-and-drop in the explorer or “Move file to…” / “Move folder to…” with a folder picker. A move can create the destination folder when the picker allows a new path.
- Moving a folder moves its entire subtree. If a moved file would collide with a same-named file in the destination folder, generate a unique name rather than overwriting.
- A successful rename/move updates the tree and the active tab title.
- External rename/move events from the filesystem are reconciled the same way when possible.

### Link updates after rename/move

- By default, renaming or moving a file updates every internal link that resolves to it:
  - wikilink targets and embed targets,
  - Markdown link URLs and Markdown image URLs,
  - heading and block subpaths remain attached,
  - canvas file-card `file` paths and subpaths are updated,
  - custom link display text and aliases are preserved.
- The update changes only the target, not surrounding prose. Links in excluded files should still be preserved rather than silently broken.
- If “Automatically update internal links” is disabled, prompt the user to update links, with choices to update once, always update, or skip.
- A rename that changes a path used by an alias/backlink will recompute backlinks, graph edges, and unlinked mentions after the update.

## 5. Deleting files and folders

- Delete triggers: context menu, command palette, Delete/Backspace on a selected explorer row, or the editor’s “More options → Delete file”.
- The setting **Confirm before deleting files** is on by default. When on, show:
  - title/body: `Are you sure you want to delete “<name>”?`
  - where the file will go (system trash, `.trash`, or permanent),
  - a Delete button, a Cancel button, and a “Don’t ask again” option.
- For a non-empty folder, explicitly warn that all files inside will also be deleted. Confirmation is required before proceeding.
- Deletion destination setting:
  1. **Move to system trash** (default),
  2. **Move to Obsidian trash** in the vault’s hidden `.trash` folder,
  3. **Permanently delete**.
- If moving to system trash fails, report the failure and tell the user to change the deleted-files setting, rather than silently deleting.
- Deleting a note leaves its attachments in place by default. If “Delete attachments when deleting files” is enabled, support Always / Ask each time / Never and remove only attachments no longer used elsewhere when selected.
- Deleting a file removes it from the explorer, tabs, graph, backlink index, and link resolution. Incoming links remain in their source files and become unresolved. If the user later creates the missing target, they resolve again.
- Deleting a folder removes all descendants and confirms the non-empty case first.
- There is no in-app undo for a completed permanent delete; if the destination is trash, restoration is through the OS or the `.trash` folder.

## 6. File-type handling

Recognized extension families are case-insensitive.

| Family | Extensions | Default opening behaviour |
|---|---|---|
| Markdown | `md` | Reading/editing view in the current pane. |
| Canvas | `canvas` | Canvas view. |
| Images | `avif`, `bmp`, `gif`, `jpeg`, `jpg`, `png`, `svg`, `webp` | Image viewer; openable in a tab and embeddable. |
| Audio | `3gp`, `flac`, `m4a`, `mp3`, `oga`, `ogg`, `opus`, `wav` | Audio player; openable in a tab and embeddable. |
| Video | `mkv`, `mov`, `mp4`, `ogv`, `webm` | Video player; openable in a tab and embeddable. |
| PDF | `pdf` | Built-in PDF viewer; openable in a tab and embeddable. |
| Bases (optional) | `base` | Bases view when that feature is present. |
| Unknown | anything else | Open with the OS default application on desktop; unsupported/disabled on mobile unless allowed by “Show all file types”. |

- `.md` is omitted from displayed note names and may be omitted in links. Every other extension must be included when linking or embedding.
- Images, audio, video, and PDFs have both a **link form** (opens the viewer) and an **embed form** (renders inline). Markdown links and wikilinks are accepted for both.
- Opening an attachment from a link or explorer uses a viewer tab and preserves the file’s path. Unsupported files show a clear error rather than attempting to parse them as Markdown.
- A note is never opened by a binary viewer; a PDF/canvas/image/video file is never opened by the Markdown editor.

## 7. Wikilinks, embeds, aliases, and resolution

### Supported forms

- `[[Note]]` — wikilink to `Note.md` (or a file named `Note`).
- `[[Note.md]]` — explicit extension.
- `[[Folder/Note]]` and `[[Folder/Note.md]]` — vault-root-relative path.
- `[[Note#Heading]]`, `[[Note#Heading#Subheading]]` — heading anchor; subheadings use additional `#` separators.
- `[[Note#^block-id]]` — block anchor. Block identifiers may contain letters, digits, and dashes.
- `[[#Heading]]` — a heading in the current note.
- `[[Note|Custom display]]`, `[[Note#Heading|Display]]` — custom display text.
- `![[Note]]` — embed; `![[Note#Heading]]`, `![[Note#^block]]` — embedded section.
- Markdown equivalents: `[Display](Folder/Note.md#Heading)` with URL-encoded spaces; `![Alt](image.png)` for embeds.

### Resolution algorithm

For a link target taken from a source note at path `sourcePath`:

1. Strip any `#subpath` and `|display` portions for file lookup.
2. If the target is empty, resolve to the source note itself.
3. If the target is relative (`./` or `../`), resolve it against the source note’s folder.
4. If the target begins with `/`, resolve it as a vault-root path.
5. If the target carries an extension, look up that exact filename; otherwise first try the literal filename and then the filename with `.md` appended.
6. When a bare basename has multiple candidates, prefer files in the same folder subtree as the source note. Remaining candidates are ordered by shortest path, then stable discovery order.
7. If there is no match, retain an unresolved link. The link is shown in link styling and clicking it offers to create the note. When the link includes a folder path, creation must use that folder path.

- Resolution is case-insensitive on the lookup side while preserving original display casing. Heading and block ID matching is exact after trimming (case-insensitive for canvas subpath updates where already stored that way).
- A wikilink to a non-Markdown file must include its extension; a bare attachment name without extension must not accidentally resolve to a different file type.
- Links inside code blocks or inline code are not parsed as internal links.

### Aliases

- `aliases` is a YAML frontmatter list on a note. Each entry is an alternative human name for that note.
- Aliases are **not** independent link targets in resolution. Typing an alias in link autocomplete suggests the real note and inserts `[[Real note|Alias]]`, not `[[Alias]]`. `[[Alias]]` resolves only if an actual file with that name exists.
- Link display text after `|` overrides the note basename and overrides an alias for that single link.
- Aliases participate in:
  - link autocomplete suggestions,
  - unlinked-mention detection in Backlinks,
  - search and quick-switcher metadata.
- When an unlinked alias mention is converted to a link, the created link preserves the alias as display text.
- Changing an alias does not rename the file. Backlinks and unlinked mentions should refresh after the property is edited.

### Rename and subpath maintenance

- Renaming a listed note updates wikilinks and Markdown links to the new name/path while preserving display text and anchors.
- Renaming a heading updates links that target that heading; renaming a block ID updates links that target that block, within the limits of the app’s link-update support.
- Canvas cards referencing renamed files update their stored `file` path and keep `subpath` anchors.

## 8. Settings that affect file behaviour

- Default location for new notes: vault root / same folder as current file / specified folder.
- Use `[[Wikilinks]]`: on by default; off causes autocompleted internal links to be generated as Markdown links instead.
- New link format: shortest path when possible / path from current file / path from vault folder.
- Automatically update internal links: on by default.
- Default location for new attachments: vault root / same folder as current file / subfolder under current folder / specified folder.
- Show all file types: off by default.
- Confirm before deleting files: on by default.
- Deleted files: system trash / `.trash` folder / permanently delete.
- Excluded files: paths or regular expressions hidden from search, graph, and unlinked mentions and deprioritized in link suggestions.

## 9. Acceptance checklist

- Creating a note from the explorer enters inline naming with error messages for empty, leading-dot, invalid-character, and duplicate names.
- New notes obey the configured default location; folder context actions override it.
- Same-folder duplicates are rejected; duplicates in different folders are allowed and link resolution prefers the same folder, then the shortest path.
- Renaming or moving a file updates links, embeds, backlinks, graph edges, and canvas file cards by default, preserving display text and anchors.
- Deleting a file shows the appropriate confirmation and destination text; deleting a non-empty folder warns about its contents.
- Markdown, canvas, images, audio, video, and PDF files open in their correct viewers; unknown extensions are hidden unless enabled.
- `[[Note]]`, `[[Folder/Note]]`, headings, blocks, `|display`, aliases, and embeds resolve according to the rules above, with unresolved links remaining clickable and creatable.
