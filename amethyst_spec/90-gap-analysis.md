# 90 — Clean-room gap analysis

Snapshot 2026-12-26 18:57: HEAD `d5ab111fee` plus in-flight edits to
`src/app.blood` and `src/theme.blood` (concurrent implementer). `blood test`:
62 passed, 0 failed. No source edited. Legend: **P0** breakage/data loss,
**P1** major missing behaviour, **P2** polish. Chapters ordered by impact.

Top gaps: (1) attachments never scanned (`vault.blood:walk`); (2) canvas loses
schema fields/edge ids; (3) reading view is editable; (4) no context menus or
settings modal; (5) right sidebar is one page, not tabs; (6) graph has no
settings/filters/hover/drag; (7) search is substring-only; (8) default mode
Source, `Mod+B`/`Mod+K` conflict with spec; (9) no rename validation/move/trash;
(10) canvas has no resize/multi-select/snap/undo.

---

## 15 — Files & folders — P0
**Have:** `create_note`/`create_canvas` with unique `Untitled N`
(`vault.blood:68-90`), md/canvas wikilink resolution (`links.blood:102`),
rename/delete modals, link index rebuild.
- `vault.blood:17` `walk` keeps only `.md`/`.canvas` (`scan_all` unused):
  attachments never reach explorer/index/search/graph/links — scan all types and
  filter unsupported ones only for the explorer.
- `update.blood:419` `do_rename` only replaces `[[<old stem>` literals; misses
  Markdown links, embeds, canvas cards, extension-qualified paths, and the
  update-links prompt — rewrite via `links.extract` across all files.
- `update.blood:468` `do_delete` shells out to `rm -f`; no system/.trash
  destinations, no "Don't ask again", no folder/backlink warning — add trash
  helper and confirmation copy per setting.
- No move/drag-move, duplicate, folder rename or folder delete.
- No name validation: empty, leading dot, `/ \ : * ? " < > |`, `# | ^` accepted
  by rename/create — validate and keep the field open with an inline error.
- `NewFolderOpen` makes `New folder`/`New folder N` immediately; spec is
  `Untitled` + inline rename in tree.
- No "Default location for new notes" setting (always current tab's folder);
  unresolved-link creation ignores the link's folder path.

## 06 — Editor — P0
**Have:** char-column soft wrap (`editor.blood:81`), per-line preview renderer
(`render.blood:draw_source`), reading preview for all block kinds, per-file
undo/redo, autosave, inline title text, drag selection.
- Reading view is writable: `render.blood:137` `preview_event` sends any text
  key to `.PreviewText`, which sets `.Source` and inserts. Spec: read-only.
- Default mode is Source (`app.blood:boot`, `fresh_app.mode`); spec's default is
  Live Preview editing, with a separate Source mode (currently no distinction).
- `render.blood:416` `inline_title` is static: no click-rename, no F2;
  `Mod+N` (`NewNoteOpen`) focuses the body, not the title, and doesn't select it.
- Properties block is read-only `key: value` rows (`render.blood:174`): no type
  icons, typed editors, tag pills, collapse, add row, or invalid state.
- No in-note find/replace (`Mod+F`/`Mod+H`), list continuation on Enter,
  ordered increment, Tab/Shift+Tab list indent, autopair, or editor commands
  (`Mod+D`, `Mod+L`, `Mod+/`, `Mod+;`).
- `draw_source`: active line loses heading size and isn't highlighted; checkboxes
  not clickable in editor; tables flat text; tags inline not pills; no
  footnotes; `![[note]]` is a link, not an embedded note.
- Image embed (`render.blood:263`) is a bordered 480×440 cell card; spec is
  inline natural-width; size suffixes dropped by `markdown.media_target`.
- Readable line length hard-coded 760px (spec 700), side margin 28 (spec 32),
  no toggle; no move/duplicate line or multi-cursor.

## 02 — File explorer — P0/P1
**Have:** collapsible tree (`render.blood:tree_rows`), active-file highlight,
new note/canvas/folder header buttons.
- `tree_rows` merges folders and files and sorts by full path — folders are not
  always first; fix with folders-first natural case-insensitive sort.
- Missing header controls: sort (6 options, persisted), auto-reveal,
  collapse/expand-all, search filter (`shell.blood:draw_sidebar`).
- Rows: 6px+16/level padding (spec 12 container+24 row, 16/level), no 1px
  indent guide, selection uses `p.border` not 6.7%/15% accent, no extension tag.
- No `Mod`-click new tab, `Mod+Alt`-click split, Shift range, Alt multi-select,
  middle-click; folders don't select on click.
- No keyboard navigation (↑↓ ←→ Enter Space F2 Esc Delete Mod+Enter), no inline
  rename on new note/folder, no context menus, no drag-drop/reorder.
- New note focuses the editor, not the inline title.

## 12 — Canvas — P0/P1
**Have:** simple JSON parse/encode, pan (empty drag), pointer-anchored wheel
zoom, card drag, port-drag connect+arrow, double-click create, modal text edit,
single selection/delete, dot grid, empty hint, gesture auto-save.
- **Data loss:** `canvas.blood:41` `parse_root` reads only node
  id/type/text/file/x/y/w/h and edge fromNode/toNode/label; `canvas.blood:85`
  `encode` writes no edge `id` (invalid JSON Canvas), no
  color/subpath/url/label/background, no side/end/color fields; unknown fields
  dropped — full-schema parse/encode plus preserved extras.
- Defaults: text node 250×80 (parse) / 260×100 (add_card) vs spec 250×60; file
  400×400; sides recomputed, not stored (default top/right/bottom/left logic).
- No resize handles/min 50×50; no multi-select, marquee, Shift-click, Mod+A,
  arrow nudge, snapping, Shift-drag, Alt-drag duplicate, copy/paste/cut, groups.
- Controls: only bottom-right zoom/reset/add (`canvas_view.blood`); spec wants
  bottom-centre card bar (Add card / note / media, click and drag-create) and
  top-right stack (settings/read-only, zoom in/reset/fit/out, undo/redo, help).
- No note/media/web/group cards, file picker, or drops from explorer/OS.
- Edges: no hit area/selection, label edit/show, direction/colour controls,
  endpoint re-drag, create-menu on empty drop, or follow-connection.
- Zoom 0.25–2.5, buttons ×0.85/×1.18 (spec 6.25–200%, ≈×1.414); no zoom-to-fit
  /selection; wheel always zooms (spec default pans; Mod+wheel zooms); no
  Space-drag or Shift+1/2.
- No 30.8% placeholder threshold, read-only mode, help, PNG export, drag undo,
  in-place editing, or file-card preview (cards show path text only).

## 14 — Right sidebar — P1
**Have:** single scroll panel (`shell.blood:draw_right`) with Bookmarks,
read-only Properties, Linked Mentions, Outgoing Links, Tags, flat Outline.
- Not tabs: spec has icon tab strip with Backlinks / Outline / Properties (+ All
  properties), close buttons, contextual vs linked tabs; current page fuses all.
- Backlinks: no header "Backlinks", per-file counts, snippets, scroll-to-line,
  collapse/sort/filter, **unlinked mentions** (title/aliases) or Link button.
- Outline: no click-to-scroll/cursor, active-section tracking, collapsible
  hierarchy, drag reorder, or auto-scroll.
- Properties: read-only; edits via modal; no typed editors (text/list/number/
  checkbox/date/datetime/tags/aliases), type menu, inline commit, validation,
  empty/invalid states; no vault-wide All properties view.
- Opens by default (`right: true`) though spec says collapsed on fresh vault;
  width 280 fixed (spec 300, min 200, resizable).

## 13 — Graph view — P1
**Have:** static layout for .md/.canvas files (`graph.blood:36`), dedup edges,
degree radius, hover ring, labels under nodes, zoom buttons/wheel, click-open.
- Only md/canvas nodes: no tags, attachments, unresolved links, orphans toggle,
  excluded patterns; all accent colour instead of type/group colours.
- Hover ring only: incident edges don't raise, others don't dim, neighbour
  labels aren't pinned; nodes not draggable (no panning either); wheel not
  pointer-anchored; no arrow-key/+/- zoom.
- No settings panel at all: Filters (search, depth, neighbour links, in/out,
  tags, attachments, existing-only, orphans), Groups, Display (arrows, fade,
  node size, link thickness, animate), Forces sliders, reset. No local graph.
- Zoom 0.6–1.9 (spec 1/128–8×); no arrowheads; linear radius 4.5–10 vs
  `max(8, min(3√(w+1), 30))`; no label fade.
- Click ignores modifiers (Mod+click new tab, Mod+Shift-click split); no
  right-click file menu, no tag-node click; graph replaces pane content rather
  than being a titled tab.

## 11 — Search view — P1
**Have:** `Mod+Shift+F`/ribbon opens modal; case-insensitive substring search,
line+snippet rows, ↑↓/Enter, tag prefill.
- Overlay, not a view: no search row/options bar/result count/explain panel.
- `search.blood:15` breaks after the first matching line per file; no match
  count, file grouping, highlight, or collapse.
- No query syntax: quotes, `/regex/`, `-`, `OR`, `( )`, `path:`, `file:`,
  `content:`, `tag:`, `line:`, `block:`, `section:`, `[prop]`, `task:`,
  numeric/boolean/EMPTY.
- No match-case, sort, collapse-all, more-context, explain-terms, recents,
  copy-results; clicking a result doesn't scroll to the match.

## 07 — Quick switcher — P1
**Have:** `Mod+O`/`Ctrl+K`/ribbon, autofocus, recents-then-all when empty, fuzzy
ranking, ↑↓/Enter.
- No 20 cap; empty query appends every file after recents (spec: recents only).
- No aliases, unresolved links, bookmarks, file-type settings, or create row
  (Enter on no match does nothing).
- Single subsequence over full path: no token/accent matching, highlights, or
  path secondary; no `Mod+Enter`, `Mod+Alt+Enter`, `Shift+Enter`, Tab complete,
  hover-select, context menu; copy/placeholder/hints/empty state differ.
- `Mod+K` alias conflicts with spec's insert-link.

## 08 — Command palette — P1
**Have:** `Mod+P`, fuzzy filter, ↑↓/Enter, runs ~24 commands
(`shell.blood:19` `palette_commands`).
- Flat names, no `Category:` prefix styling; most spec commands missing
  (bold/italic/comment, delete paragraph, checkbox, insert/follow link,
  reading/source toggle, find, new-in-pane, tabs, rename, settings, help,
  back/forward, split right/down, copy path, add property, export PDF).
- No pinned/recent ordering, pin indicator, hotkey column, right-click
  pin/unpin, or "Go to hotkeys"; fuzzy-only filtering, no staged match/<3 rule.
- Placeholder and empty-state text differ.

## 09 — Keyboard & focus — P1
**Have:** `Mod+O/P/K` switcher, `Mod+Shift+F`, `Mod+N`, `Mod+S`, `Mod+E`,
`Mod+B` sidebar, `Mod+G`, `Mod+Z/Shift+Z`, `Mod+A`, overlay Esc/Enter/↑↓
(`update.blood:1460-1476`).
- Conflicts: `Mod+B` toggles sidebar (spec: bold); `Mod+K` switcher (spec:
  insert Markdown link).
- Unbound: `Mod+W`, `Mod+T`, `Mod+Shift+T`, `Ctrl+Tab`, `Mod+1..9`,
  `Mod+Shift+N`, `F2`, `Mod+,`, `F1`, `Mod+Alt+Left/Right`, `Mod+F/H`, `Mod+L`,
  `Mod+D`, `Mod+/`, `Mod+;`, word-delete, line move/duplicate, multi-cursor,
  `Mod+Y`.
- `Escape` global handler only closes overlays; doesn't collapse selection.
- No focus trap, restore-to-opener, or query select-all on open.

## 10 — Dialogs, menus, notices — P1
**Have:** centered overlay cards with buttons and Esc/Enter/↑↓; delete, rename,
sync, import, history, workspace, template, property dialogs.
- No context menus anywhere (file/folder/tab/editor/canvas/graph/backlinks).
- No scrim, close `×`, click-outside dismiss, Tab trap, focus restore, stacking;
  overlays render only inside the centre pane (ribbon/sidebars stay live).
- No notice/toast system; feedback is permanent `s.status` text, no auto-dismiss
  or action buttons.
- Settings modal entirely absent (`Mod+,` unbound); no categories/search.
- Delete copy always says "permanently removes"; rename is basename-only with no
  inline error; no PDF export, pickers, or vault manager.

## 05 — Theme tokens — P1/P2
**Have:** dark/light base scale, accent, code, selection, link colours roughly
match in `theme.blood`.
- In-flight: palette now adds `faint`, `accent_1/2`, `hover`, `selected`,
  `scrim`, `focus_border`, `tag_bg` plus layout constants, but shell/render do
  not consume them yet (hard-coded colours/sizes remain).
- UI type hard-coded 10.5–14.5 (spec 12/13/15); icon opacity 0.85 and focus
  rings unused; radii 4/5/6/7 mixed; hover is `accent_soft` not 6.7%; no
  scrollbar styling; inline title 28 vs H1 25.9; code block radius 6 vs 8.
- No settings UI to change theme.

## 03 — Tabs — P2
**Have:** 40px strip, active 10px top radius, close `×`, inline `+`, sidebar
toggles, read/edit/split mode buttons.
- `×` shown on every tab (spec: active only); no tab-type icons; inactive text
  muted not faint; no 1px dividers, concave ears, 320 max-width or shrink;
  `+` opens a note instead of an empty tab (`Mod+T` unbound).
- No tab-list dropdown/overflow, drag reorder, pane drop zones, context menu,
  stacked tabs, reopen-closed; no sidebar tab strips or empty-tab placeholder.

## 01 — Layout — P2
**Have:** 44px ribbon, sidebars, centre, 40px tab strip, narrow-window fallback,
split panes via commands, status bar.
- Ribbon starts at y=0 (no 40px top spacer), no bottom settings/help group,
  no show/hide setting, no right ribbon.
- Sidebars fixed 264/280 (spec 300, resizable 200–80%, 140ms collapse); no
  handle, no resize.
- Vault switcher is top-of-sidebar (no menu/tooltip); spec puts it in a bottom
  vault-profile footer with Help/Settings.
- No 40px view header (back/forward, breadcrumbs, editable title, view action).
- Global `pane_axis` only: no per-split direction/nesting/proportions, divider
  drag/reset, 200px min; split resets cursor to end instead of duplicating state.
- Only theme/last note/mode/sidebar persisted; window title fixed "Amethyst".

## 04 — Status bar — P2
**Have:** bottom row with Offline, path, message, words, reading time, chars,
vault name.
- Flow row across the window, not fixed bottom-right overlay with 8px top-left
  radius and top/left border.
- Missing spec items: backlinks count (hidden if no file), properties count
  (>0 only), mode icon menu; reading time/offline/path/vault are non-standard.
- Not hidden for non-Markdown views; no selection-scoped count, 200ms debounce,
  tabular numerals; `active_text(s).len()` is bytes; "1 words" unpluralised;
  `theme.format_count` unused; items not clickable.

## 16 — Attachments & embeds — P2 (media P1)
**Have:** image thumbnail when one exists, audio play/stop, generic media chip
opening externally, `![[…]]`/`![…]` parsed at line start.
- No size suffixes (`|100`, `|100x145`, Markdown form) — `media_target` strips
  them; no `#invert`, alt text, inline natural-width, lightbox, or missing-media
  fallback; image is a bordered 480×440 card.
- No real audio player (seek/time/volume), no video player, no PDF viewer or
  `#page=/#height=`; no note-embed excerpt or canvas minimap; mid-paragraph
  embeds become links.
- No attachment drop/import/location settings, no unique copy-rename, no
  link-update on attachment rename/delete; canvas cards don't render media.

---

Notes: tests pass but only exercise the pre-spec UI (62 cases in
`ui_tests.blood`); most behaviours above are untested. Highest-impact next:
(1) scan attachments, (2) read-only reading mode + Live Preview default,
(3) context menus + settings modal, (4) right-sidebar tabs, (5) full canvas
schema, (6) graph settings + hover/drag.
