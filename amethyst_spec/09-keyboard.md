# 09 — Keyboard and Focus

Behavioural spec for Obsidian 1.16.2's default key bindings and how focus
moves between contexts. `Mod` is `Ctrl` on Windows/Linux and `Cmd` on macOS.

## Global default key bindings

### Files and navigation

| Action | Command id | Default |
|---|---|---|
| Quick switcher | `switcher:open` | `Mod+O` |
| Search current file menu | `switcher:search-file-menu` | `Mod+Shift+\` |
| Search in all files | `global-search:open` | `Mod+Shift+F` |
| New note | `file-explorer:new-file` | `Mod+N` |
| New note in new pane | `file-explorer:new-file-in-new-pane` | `Mod+Shift+N` |
| Rename file | `workspace:edit-file-title` | `F2` |
| Navigate back | `app:go-back` | `Mod+Alt+Left` |
| Navigate forward | `app:go-forward` | `Mod+Alt+Right` |
| Graph view | `graph:open` | `Mod+G` |
| Quick switcher / command palette | see above | `Mod+O` / `Mod+P` |
| Open settings | `app:open-settings` | `Mod+,` |
| Open help | `app:open-help` | `F1` |

### Tabs and panes

| Action | Default |
|---|---|
| New tab | `Mod+T` |
| Close current tab | `Mod+W` |
| Close window | `Mod+Shift+W` |
| Undo close tab | `Mod+Shift+T` |
| Next tab | `Ctrl+Tab` (mac: `Cmd+Shift+]`) |
| Previous tab | `Ctrl+Shift+Tab` (mac: `Cmd+Shift+[`) |
| Go to tab 1–8 | `Mod+1` … `Mod+8` |
| Go to last tab | `Mod+9` |

### Editor

| Action | Command id | Default |
|---|---|---|
| Toggle bold | `editor:toggle-bold` | `Mod+B` |
| Toggle italic | `editor:toggle-italics` | `Mod+I` |
| Toggle comment | `editor:toggle-comments` | `Mod+/` |
| Delete paragraph | `editor:delete-paragraph` | `Mod+D` |
| Toggle checkbox status | `editor:toggle-checklist-status` | `Mod+L` |
| Insert Markdown link | `editor:insert-link` | `Mod+K` |
| Follow link under cursor | `editor:follow-link` | `Alt+Enter` |
| Open link under cursor in new tab | `editor:open-link-in-new-leaf` | `Mod+Enter` |
| Open link under cursor to the right | `editor:open-link-in-new-split` | `Mod+Alt+Enter` |
| Open link under cursor in new window | `editor:open-link-in-new-window` | `Mod+Alt+Shift+Enter` |
| Find in note | `editor:open-search` | `Mod+F` |
| Find & replace in note | `editor:open-search-replace` | `Mod+H` (mac: `Mod+Alt+F`) |
| Toggle reading view | `markdown:toggle-preview` | `Mod+E` |
| Save current file | `editor:save-file` | `Mod+S` |
| Add file property | `markdown:add-metadata-property` | `Mod+;` |
| Indent / outdent list | — | `Tab` / `Shift+Tab` (also `Mod+]` / `Mod+[`) |
| Move line up / down | — | `Alt+ArrowUp` / `Alt+ArrowDown` |
| Duplicate line up / down | — | `Shift+Alt+ArrowUp` / `Shift+Alt+ArrowDown` |
| Add cursor above / below | — | `Mod+Alt+ArrowUp` / `Mod+Alt+ArrowDown` |
| Undo / redo | — | `Mod+Z` / `Mod+Shift+Z` (also `Mod+Y`) |
| Select all | — | `Mod+A` |
| Go to start/end of line | — | `Home` / `End` (mac: `Cmd+←/→`) |
| Go to start/end of doc | — | `Mod+Home` / `Mod+End` |
| Delete word back/forward | — | `Mod+Backspace` / `Mod+Delete` |
| Toggle fold on current line | — | `Mod+Shift+[` style defaults via commands |

Most editor formatting commands are only active while an editor has focus.
All are user-rebindable in Settings → Hotkeys; a user binding overrides the
default, and conflicts are flagged.

## Focus by context

### 1. Editor focus

- When a note is active, typing goes to the editing surface; the caret is
  visible and the active line is unfolded (raw syntax).
- Global hotkeys still fire (`Mod+P`, `Mod+O`, `Mod+N`, …) unless the editor
  consumes them (e.g. `Mod+C` with a selection copies text).
- `Escape` in the editor collapses a selection to its end and closes any open
  suggestion popup (autocomplete, link suggestion, tag suggestion) without
  leaving the editor.
- `Tab` is consumed by the editor for indentation / list indent; `Shift+Tab`
  outdents.
- Opening a modal steals focus; closing that modal returns focus to the
  editor and restores the caret.
- Right after creating a note, the inline title (not the body) holds focus;
  pressing Enter/blur hands focus to the body editor.
- `Mod+P`/`Mod+O` while typing in the editor open the modal and select the
  query input; the editor keeps its caret for when focus returns.

### 2. File explorer focus

- Clicking the file explorer gives it keyboard focus; the selected row is
  highlighted.
- `ArrowUp`/`ArrowDown` move the selection; `ArrowLeft`/`ArrowRight`
  collapse/expand folders (or move to parent/child); `Enter` opens the
  selected file.
- `F2` renames, `Delete`/`Backspace` deletes (with confirmation), `Mod+N`
  creates a note in the selected folder.
- Typing while the file explorer has focus does not filter; filter is
  available via the explorer's own search box/hotkey.
- `Escape` clears selection focus back toward the editor/workspace.

### 3. Modal and suggestion focus

- Opening any modal (quick switcher, command palette, settings, dialog)
  moves focus to its primary input or first control and traps `Tab` within
  the modal.
- Suggestion modals (switcher, palette) capture `ArrowUp`/`ArrowDown` and
  `Enter`; `Tab` has modal-specific meaning (completes path in the switcher,
  is ignored in the command palette).
- `Escape` closes the topmost modal/sub-menu and restores focus to the
  element that opened it.
- Saving/confirming a dialog with Enter triggers the default (accept) button
  when focus is in a single-line input; destructive dialogs default focus to
  the safe action and require explicit confirmation.
- Overlays stack: a context menu opened from a modal closes before the modal
  on repeated Escape presses.

### 4. Search view focus

- The search input is focused when the search view opens; typing edits the
  query.
- `Enter` in the input starts/refreshes the search (touch); on desktop,
  results update as you type (coalesced) with `Enter` forcing a run.
- With results focused: `ArrowUp`/`ArrowDown` move the focused result,
  `Enter` opens it, `Mod+Enter` opens in a new tab, `ArrowLeft` collapses a
  file group / goes to parent, `ArrowRight` expands, `Shift+ArrowUp/Down`
  reveal more matches around a result.
- `Escape` in the search options / suggestion popup closes the popup only.

### 5. Killing focus / global Escape

- `Escape` is context-sensitive: closes a menu/suggestion/modal first; if
  nothing is open it collapses selections in the editor.
- `Mod+W` from any editor closes the tab; if the last tab closes the pane
  reverts to an empty tab.
- When no editor is focused, global commands (palette, switcher, search,
  new note) still work.

## Keyboard customization and conflicts

- Settings → Hotkeys lists every command with its default and current
  assignment; users can search, filter (All / Conflicts / Unassigned /
  Assigned / Assigned by me), filter by hotkey, and press a new key chord
  (capture mode shows "Press hotkey...").
- Assigning a chord already used by another command shows a conflict warning
  naming the other command.
- Deleting a custom hotkey restores the default; "Restore default" resets the
  command.
- Modifier labels use platform symbols on macOS (`⌘`, `⌥`, `⇧`, `⌃`) and
  text names on Windows/Linux (`Ctrl`, `Alt`, `Shift`).
