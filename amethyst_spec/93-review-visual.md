# 93 — Clean-room visual review (screenshots)

Snapshot 2026-12-26, `src/` at `d3c7724030`. Render copy `/tmp/amethyst-render`,
config/vault in `/tmp/vis-home` (vault `/tmp/amethyst-demo`), Xvfb `:91`
1440×900, window 1320×860, screenshots in `/tmp/vis/shots/` (crop 1320×860).
No source edited. Every shot came from `/tmp/vis/shot.sh <name> <theme>
<mode 0/1/2/3> <note> <sidebar 1|0> [keys]`.

Covered: reading, editing (Live Preview), split, canvas dark+light, graph
dark+light, quick switcher (empty + query), command palette, settings dark+light,
search, right sidebar, right-click on tree/canvas, narrow window, new note, F1.
(The `X` glyph at the pointer in the shots is Xvfb's default cursor, not the app.)

## P0

### 01/04 — Window content is clipped at the bottom edge (whole app)
- **Did:** launch in any state (`01-reading.png`, `03-canvas.png`,
  `13-graph.png`, `17-narrow.png`; zoom `zoom-footer2.png`).
- **Saw:** the bottom ~20 px of the layout falls below the window edge. The left
  sidebar's vault-profile footer is cut in half — only the top sliver of the
  vault icon, chevron and Help/Settings gear is visible, so it is unusable. The
  canvas control bar (`zoom-canvasctl.png`) and the graph hint ("Click a node to
  open it · scroll to zoom") are sliced the same way.
- **Spec:** 01 "Vault profile footer … flex: 0 0 auto", status bar overlays
  (04 "min-height 18 px"); the shell must fit the 860 px window.

### 12 — Canvas has no bottom card bar and no right-hand control stack
- **Did:** open `Ideas.canvas` (dark `03-canvas.png`, light `16-canvas-light.png`).
- **Saw:** the only canvas chrome is one bar at the **bottom-right**, behind the
  status bar: zoom−, `100%`, zoom+, `+`. No centre-bottom Add card / Add note
  from vault / Add media from vault; no canvas settings, zoom-to-fit, undo/redo,
  help, or selection action bar; no card name headers.
- **Spec:** 12 §3 "Floating card bar (bottom centre) … three icon buttons",
  §10 "Upper-right control stack", "Selection action bar".

## P1

### 10/12/02 — No context menus anywhere
- **Did:** right-click a file row (`14-contextmenu.png`), empty canvas and a
  card (`19-canvas-menu.png`).
- **Saw:** nothing (only hover). No file menu, no canvas empty-space menu, no
  tab menu. **Spec:** 10 "Context menus"; 12 §3/§5; 02 root file menu.

### 13 — Graph has no settings panel
- **Did:** Ctrl+G dark `13-graph.png`, light `21-graph-light.png`.
- **Saw:** only a header (counts, zoom in/out, fit, compass, Back). No Filters /
  Groups / Display / Forces panel, so Tags, Attachments, Orphans, arrows, node
  size and forces are unreachable. **Spec:** 13 §6.

### 13 — Graph layout pinned to the viewport rim, edges invisible in light
- **Did:** same shots.
- **Saw:** 8 nodes pushed to the perimeter (top y≈137, right x≈1255, bottom
  y≈760); `Long`, `Ideas`, `Empty`, `Untitled` clipped at the pane corner. The
  linked trio is strung along the bottom edge. In light theme the
  Welcome–Reading Notes edge is nearly invisible; every node uses the same
  accent. **Spec:** 13 §4 "settle", §3 focused vs muted node colour.

### 10 — Settings is a small flat card, not the spec settings modal
- **Did:** Ctrl+, dark (`06-palette-enter.png`), light (`20-light-settings.png`).
- **Saw:** ≈560×210 card; categories are one text line ("Editor · Files and
  links · Appearance · Hotkeys · Core plugins · About") with no sidebar, no
  active highlight and no "Search settings"; controls read as plain text
  ("Dark", "On", "Live Preview"). Light theme: card is white-on-white with no
  shadow. Opening Settings also hides the root tab strip (`06`, `20` vs `01`).
- **Spec:** 10 "Settings modal" (left categories with highlight, search, row
  controls); 05 modal radius 12 + shadow.

### 11 — Search is a small modal, not the spec search view
- **Did:** Ctrl+Shift+F, typed `math` (`15-search.png`).
- **Saw:** "Search vault" suggestion modal (`1 result`, row `Welcome:40` /
  `## Math & code`) — no options bar (match case, sort, collapse, explain), no
  highlighted snippet, no count sentence, no recent queries. **Spec:** 11 "Opening
  and layout" (workspace view).

### 07/08/10 — Modals do not dim the workspace (no scrim)
- **Did:** switcher (`04`, `07`), palette (`05`), search (`15`), settings (`06`).
- **Saw:** modal floats over an unchanged workspace; no `--background-modifier-cover`.
  **Spec:** 10 "A modal is a centered panel over a dimmed backdrop"; 05 cover token.

### 08 — Command palette first row clipped under the input
- **Did:** Ctrl+P, typed `sett` (`05-palette.png`, zoom `zoom-pal-row.png`).
- **Saw:** the highlighted first result ("Workspace: Close current tab") is
  cut off at the top and overlaps the query field. **Spec:** 08 rows whole.

### 01 — Narrow window does not reflow
- **Did:** resize to 700×860 (`17-narrow.png`).
- **Saw:** sidebar stays at 300 px, note column is 320 px and text is cut
  mid-word at the pane edge ("your vaul", "…Am"); no scroll; tab-list and
  right toggle still squeezed in. **Spec:** 01 "narrow/mobile layouts the two
  sidebars become slide-over drawers".

## P2

- **01 header:** view action (book/pencil) sits at x≈880 in a 975 px pane
  (`01-reading.png`), x≈737 with right sidebar (`12-rightside.png`) — spec 01
  says right-aligned.
- **04 status bar:** `1 backlink` sits at the root pane's left edge, mode icon
  centred, counts right — spec 04 says fixed bottom-right, right-aligned.
- **03 tabs:** active tab lacks concave "ears"/1 px outline; single tab ~330 px
  then stops.
- **01 ribbon:** 11 icons in one group; Help/Settings bottom group never visible
  (see P0 clipping) — spec 01 top/bottom groups.
- **01 sidebar strip:** toggle + new note + search buttons instead of icon-only
  view tabs; explorer header repeats new-note/search → two toolbars.
- **12 edges:** curves overshoot — `Daily journal → Welcome.md` curls off the
  top edge and back, `New card → Welcome.md` loops past the card into a hook;
  curves cross over cards (03, 16, 19). Spec 12 §6 control offsets.
- **12 cards:** no selected/accent state, no edge midpoint connectors, no card
  names (Show card names default always); file label is raw `Welcome.md`.
- **06 math:** `(-b ± √(b² - 4ac))/(2a)` printed as plain text in a code-like
  box in reading and editing — no fraction/radical typesetting. Spec 06 Math.
- **06 source mode:** `mode=0` (`25-source.png`) still renders headings and
  blockquote styling instead of raw `#`/`>` — spec 06 Source mode.
- **10 help:** F1 does nothing (`22-help.png`); spec 09/10 "Open help (F1)".
- **04 status counts:** `Welcome.md` read "145 words 934 characters" at first
  then "141 words 904 characters"; once "0 words 0 characters Saved"
  (`11-graph.png`). Spec 04 stable debounced counts.
- **14 right sidebar:** Backlinks draws each mention as a bordered card with
  the path; no search filter toggle, no collapse chevron on section headers.
- **07 switcher:** no matched-character highlight in rows; hint glyphs render as
  `¬`/"Shift+¬ create" (`zoom-qs.png`); no Esc/back hint row.
- **05/20 light theme:** Settings card white-on-white, active tab vs strip
  (#fff on #f6f6f6) barely distinguishable, graph edges near-invisible (`21`).

## What looked right
- Dark + light palettes (base 00/20/30, accent #8a5cf5), H1/H2 scale, 700 px
  column with 32 px margins (`01`, `24`).
- Callout box, blockquote bar, inline code chip, tasks, `md` tag pill, link
  accent colour.
- Tab strip: active `#1c1c1c` on `#282828`, faint inactive text, × only on
  active tab, `+`, tab-list chevron, right toggle (`zoom-topright.png`).
- Ribbon starts below the 40 px strip; tree indentation, chevrons, hover and
  active-row fill; explorer sort/filter icons.
- Split view (`18-split.png`): reading left, Live Preview right, divider.
- New note (`23-newnote.png`): `Untitled 1` in its own tab, inline title,
  inserted in the sorted tree.
- Graph header counts and labels; canvas dot grid; quick switcher ordering,
  path subtitle and selected row.
