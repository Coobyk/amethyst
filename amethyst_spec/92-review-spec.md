# 92 — Clean-room spec review (post-rebuild)

Snapshot 2026-12-26, working tree over `d5ab111fee` (`src/` rebuild). Compared
chapters 01–16 + `90-gap-analysis.md` against CURRENT `src/`; no source edited.
Verified from repo: `blood check` → `ok: check`; `blood test` → 70 passed, 0 failed.
Legend: **P0** spec breakage/data loss, **P1** major missing behaviour, **P2**
polish. Ordered by impact; one chapter per entry.

## P0

### 06 — Editor
- **Matches:** Live Preview effective default (`fresh_app.mode=Source` +
  `live_preview=true`; `render.draw_source` renders non-active lines), 16 px body,
  700 px column, 32 px margins, H1–H6 (`theme.HEADING_*`), inline title H1,
  undo/redo, drag selection, autosave, `Mod+E`, code copy, math, preview blocks.
- **Still off:** reading view is writable — `render.preview_event` forwards keys
  to `.PreviewText`, and `update.blood:1129` sets `s.mode = .Source` then inserts.
  `ui_tests.blood:97,358` assert this deviation. `render.inline_title` is static
  (click/F2 → rename modal); `Mod+N` focuses body, not title. Properties block
  read-only rows → `EditProp` modal (no types/tag pills/add/collapse/invalid).
  Missing: list continuation/indent, autopair, in-note find/replace, clickable
  checkboxes in editing view, active-line highlight/heading size.
- **Top fix:** make Preview read-only — drop `preview_event`/focus in
  `draw_preview` and make `.PreviewText` a no-op; `Mod+E` is the only switch.

### 15 — Files & folders
- **Matches:** unique `Untitled`/`Untitled N` (`vault.create_note/create_canvas`),
  `valid_file_name`, rename modal + inline error, wikilink/markdown resolution,
  folders-first sort, explorer header controls.
- **Still off:** attachments never enter the vault — `vault.blood:walk` keeps only
  `.md`/`.canvas` (`scan_all` exists, only `sync` uses it); explorer/index/search/
  graph/links/thumbs never see media. `do_rename` rewrites only literal
  `[[<old_stem>` — misses Markdown links, embeds, extension paths, canvas cards,
  no update-links prompt. `do_delete` runs `rm -f` — no trash destination, no
  "Don't ask again", no folder/backlink warnings, no folder delete. No move,
  duplicate, folder rename; duplicate check case-sensitive. No default-new-note
  location (`NewNoteOpen` uses root, `NewCanvasOpen` uses current folder).
  `NewFolderOpen` makes `Untitled N` immediately (no inline rename).
  `open_note_raw` pushes a new tab on every explorer open (should reuse current).
- **Top fix:** scan all files (`scan_all`) and filter unsupported types only in the
  explorer; then index/link/thumbnail attachments.

### 12 — Canvas
- **Matches:** dot grid, empty-drag pan, pointer-anchored wheel zoom clamped
  0.0625–2.0, card drag, port→connect, auto side pair, arrowhead, double-click
  250×60 text card + modal edit, single select/delete, gesture auto-save, hint.
- **Still off (data loss):** `canvas.blood:parse_root`/`encode` handle only node
  `id/type/text/file/x/y/width/height` and edge `fromNode/toNode/label`; no edge
  `id` on write (invalid JSON Canvas), no `color/subpath/url/label/background/
  backgroundStyle`, no `fromSide/toSide/fromEnd/toEnd`, unknown fields dropped.
  Parsed default text height 80 vs spec 60. No note/media/web/group cards; file
  cards render only the path string.
- **Top fix:** full node/edge schema with unknown-field preservation, always emit
  edge `id`.

## P1

### 09 — Keyboard & focus
- **Matches:** `Mod+O/P/N/S/E/G/Z/Shift+Z/A/W/,`, `Mod+Shift+F`, `F1`, `F2`, Esc
  closes overlay, Enter/↑↓ in modals.
- **Still off:** `update.blood:root_draw` binds `Mod+B`→ToggleSidebar (spec: bold),
  `Mod+K`→QuickSwitcher (spec: insert link), `Mod+T`→NewNoteOpen (spec: empty
  tab). Unbound: `Mod+Shift+N/T`, `Ctrl+Tab`, `Mod+1…9`, `Mod+Alt+Left/Right`,
  `Mod+F/H/L/D/;`, `Mod+/`, link opens, line move/duplicate, multi-cursor,
  `Mod+Y`. `render.editor_event` drops all mod keys. Global Esc always sends
  `.CloseOverlay` (doesn't collapse selection first).
- **Top fix:** rewrite the root key table to chapter-09 defaults (free `Mod+B`,
  `Mod+K`, `Mod+T`; add tab/nav/find/edit chords).

### 01 — Layout
- **Matches:** 44 px ribbon (+40 px top spacer, bottom Help/Settings, collapsed-bg
  switch), 300 px sidebars, 40 px tab strip + view header (nav/breadcrumbs/title/
  mode), 40 px sidebar strip, vault footer, narrow-window fallback, floating
  status bar.
- **Still off:** sidebars fixed (`sidebar_w`/`right_w` never mutated; no handle,
  min 200 / max 80 %, no 140 ms collapse). `split_pane` drops mode/scroll (cursor
  → `text.len()`); global `pane_axis` only — no per-split direction/nesting/
  proportions/divider drag/reset. Vault switcher has no menu/tooltip/right-click.
  Window title fixed `"Amethyst"` (`main.blood`), not vault name.
- **Top fix:** sidebar resize handles (update `sidebar_w`/`right_w`, clamp), then
  per-split divider drag/reset.

### 02 — File explorer
- **Matches:** folders-first sort, 24 px + 16 px/level rows, radius 8, active hover
  tint, chevrons, header controls (new note/folder, sort, auto-reveal,
  collapse-all, search filter), filter keeps ancestors, empty state.
- **Still off:** `CycleSort` toggles only A→Z/Z→A (missing modified/created ×2);
  folder sort not numeric-aware. No selected (15 %) / multi-select state; no
  modifier or middle click, keyboard nav, inline rename, context menu, drag-drop.
  `auto_reveal` stored but unused. No 1 px indent guide.
- **Top fix:** per-row click modifiers + keyboard nav, then a real sort menu.

### 03 — Tabs
- **Matches:** 40 px strip, 8 px padding, active 10/10/0/0 radius + tab-active bg,
  inactive faint text, close only on active, canvas type icon, `Mod+W`, `+`.
- **Still off:** tabs size to content (not `flex:1 1 0` nominal 200 px / 320 cap);
  no outline/ears/divider; no drag reorder/drop zones, context menu, pin, stacked
  tabs, reopen-closed; sidebar tabs have no close. `tb-list` chevron sends
  `.PaletteOpen` instead of a tab-list dropdown — clear mismatch; `Mod+T`/`+` open
  a note, not an empty tab.
- **Top fix:** flex-grow tabs with 320 cap and wire `tb-list` to a tab list.

### 07 — Quick switcher
- **Matches:** `Mod+O`/`Ctrl+K`, top-anchored, autofocus, 20 cap, recents first,
  fuzzy, ↑↓/Enter, `Mod+Enter`, `Mod+Alt+Enter`, `Shift+Enter`, placeholder/hints.
- **Still off:** empty query appends all files after recents (spec: recents only).
  No create row; Enter on no match does nothing. No aliases/unresolved/bookmarks,
  highlight spans, `Tab` completion, hover-select or right-click menu.
- **Top fix:** add the create row and stop padding recents with all files.

### 08 — Command palette
- **Matches:** `Mod+P`, placeholder/empty state, category prefix styling, hotkey
  column, alphabetical, pins-first, recents lift, ↑↓/↵, recents capped at 100.
- **Still off:** `palette_commands` lacks New tab, Undo close tab, Go to tab,
  Follow link, Open link new tab/right, back/forward, copy path, export PDF.
  No right-click Pin/Unpin or "Go to hotkeys" (`.PaletteTogglePin` has no UI).
- **Top fix:** extend `palette_commands`/`run_command` to the chapter-08 table
  (New tab first) + row context menu for pin.

### 10 — Dialogs, menus, notices
- **Matches:** centered cards, buttons, Esc/Enter/↑↓, delete/rename confirms,
  several feature modals.
- **Still off:** overlays render only inside `draw_center` (ribbon/sidebars stay
  live); no scrim, close `×`, click-outside, Tab trap, or focus restore. No
  context menus anywhere. No notices/toasts (`s.status` permanent). Settings modal
  is a stub (Theme / Show ribbon / Default editing mode only). No pickers, PDF
  export, vault manager.
- **Top fix:** one reusable context-menu primitive + a scrimmed window-wide modal
  wrapper (highest cross-chapter leverage).

### 11 — Search view
- **Matches:** `Mod+Shift+F` + ribbon, overlay input/snippet/`N results`, ↑↓/Enter,
  `-neg`, `path: file: content: tag: task:`.
- **Still off:** `search.blood:search` sets `Hit.line = ln` after the whole line
  loop → reports file line count, not match line; open doesn't scroll. First
  matching line only; no count/grouping/collapse/sort/match-case/explain/recents/
  copy-results. Missing queries: quotes, `/regex/`, `OR`, `( )`, `line: block:
  section:`, `[prop]`, numeric/bool/EMPTY. Still an overlay, not a view.
- **Top fix:** capture `ln` at the snippet line and jump the cursor there on open.

### 13 — Graph
- **Matches:** force layout (`graph.build`), dedup reciprocal edges, degree hover
  ring, labels, incident edge emphasis, zoom bounds 0.008–8, panel skeleton,
  arrows toggle.
- **Still off:** only md/canvas nodes; `graph_tags/attachments/orphans/depth/
  existing_only/groups` are never read by `graph.build` — panel toggles do
  nothing; forces are static text (not sliders/wired). No drag, pan, arrow-key,
  pointer-anchored wheel (`GraphZoom` ignores pointer), local graph.
  `GraphZoomFit` sets zoom=1 and panel Reset calls it. Radius linear 4.5–10 vs
  `max(8,min(3√(w+1),30))`; all accent; arrows only on hovered incident edges;
  `draw_pane` hides the tab strip for graph; click ignores Mod.
- **Top fix:** wire filter/size/force state into `graph.build` + anchored wheel
  zoom and node drag.

### 14 — Right sidebar
- **Matches:** three icon tabs (Backlinks/Outline/Properties), empty states,
  unlinked mentions, active tint, width 300.
- **Still off:** `fresh_app.right = true` (spec: collapsed on fresh vault). No tab
  close buttons / linked tabs / "Backlinks for <note>". Backlinks lack per-file
  grouping/counts/snippets/scroll-to-line/collapse/sort/filter; unlinked mentions
  have no **Link** button. Outline flat: no collapse, active section, reorder,
  auto-scroll (`OpenHeading` matches text, not offset). Properties read-only →
  modal, no typed editors/type menu/validation; no All-properties view.
- **Top fix:** default `right: false`, then per-file backlink groups + unlinked
  Link button.

### 16 — Attachments & embeds
- **Matches:** size suffix parsing (`markdown.media_size`; Markdown alt form),
  image thumb when present, audio Play/Stop, generic chip, `![[…|size]]`.
- **Still off:** attachments unscanned (see 15). Image embed is a bordered card
  capped 480×440 (spec inline natural width); `#invert` dropped; no alt/lightbox/
  missing state; no audio seek/time, video player, PDF viewer, note excerpt/canvas
  minimap; mid-paragraph embeds stay links.
- **Top fix:** resolve from the scanned list and render inline natural-width images
  using parsed `w`/`h` before adding players.

## P2

### 04 — Status bar
- **Matches:** bottom-right overlay, right-aligned gap 4, 12 px muted, order
  backlinks→properties(>0)→mode→words→chars, `theme.format_count`/`plural`,
  selection-scoped counts, frontmatter excluded, reading time/offline/path gone,
  clickable items.
- **Still off:** `draw_status` 22 px fixed box, 1 px border all sides, radius 0
  (spec min 18, top+left only, 8 px top-left radius); non-standard `s.status`
  text; no sync item; no tabular numerals.
- **Top fix:** match the box style and move `s.status` to a toast.

### 05 — Theme tokens
- **Matches:** base scale, accent ramp, text/muted/faint, scrim/focus/tag/hover/
  selected, radii, heading scale — `theme.blood` matches the tables
  (`theme_tokens_match` passes).
- **Still off:** constants unused (`FILE_LINE_W`, `EDITOR_MARGIN`,
  `TAB_NOMINAL_W`, `STATUSBAR_H`, `ICON_XS`, `RADIUS_XL`, `FONT_TEXT`,
  `LINE_HEIGHT_TIGHT`); hard-coded type/radii remain in shell/render; `accent_soft`
  used where 6.7 % hover is specified; scrollbars unstyled.
- **Top fix:** route shell/render sizes/radii through `theme` constants.

### 12 / 01 (detail)
- Canvas controls bottom-right only (spec bottom-centre card bar + top-right stack);
  wheel always zooms (spec default pans, `Mod+wheel` zooms); zoom buttons
  ×0.85/×1.18 (spec ≈×1.414, centre-anchored); no zoom-to-fit, resize handles,
  multi-select/marquee, snapping, groups, copy/paste, arrow nudge, 30.8 %
  placeholder, edge hit/label/direction edit, in-place card edit. Split copies
  cursor to end not scroll; nav arrows never disabled; `Mod+N` should focus+select
  inline title; breadcrumb separator appended after last crumb.
- **Top fix:** spec control layout + zoom-to-fit/reset-100 % first.

## 90-gap-analysis reconciliation
- **Resolved:** theme tokens exact; Live Preview default; right-sidebar tabs;
  palette categories/pins/recents; status bar counts/plural; explorer header
  controls; graph hover/edges/arrows; search operators (subset); canvas zoom clamp;
  settings modal (stub) exists.
- **Still open:** attachments scan (15/16/13/07); canvas schema + edge id (12);
  reading view editable (06); context menus/scrim/notices (10); settings stub;
  graph filters/forces/local (13); search language/grouping (11); `Mod+B`/`Mod+K`
  conflicts (09); rename/delete link updates/trash (15); canvas resize/select/snap/
  undo (12).

## Verification notes
- `blood check` passes; `blood test` 70 passed / 0 failed.
- Tests encode two deviations: `ui_tests.blood:97` and `:358` (typing/space in
  reading view edits the note). Fixing P0 #1 requires updating them.
- No screenshot inspection beyond headless UI tests.

