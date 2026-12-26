# 13 — Graph view

Behavioural specification for the global and local Graph view, based on Obsidian 1.16.2. The graph is a force-directed relationship map of the vault. It is a view, not a file format.

## 1. Purpose and view types

- **Global graph** shows all eligible files in the vault and the internal links between them.
- **Local graph** shows a bounded neighbourhood around the active note: the current file, files reachable within a selected depth, and links among the visible set.
- Both views share the same filters, colour groups, display settings, force settings, and interaction model. Local graph adds depth and neighbour-link controls.
- A graph view can be opened from the command palette, the ribbon, the file menu (Open local graph), or a split pane. A local graph can be pinned to a specific note and then remains on that note while the active tab changes.

## 2. What becomes a node and an edge

### Nodes

| Node source | Shown by default | Notes |
|---|---|---|
| Markdown notes (`.md`) | yes | Always eligible unless excluded or hidden by filters. |
| Other supported files (canvas, PDF, image, audio, video) | no, unless “Attachments” is on | Attachments are hidden by default. |
| Unresolved links | yes, unless “Existing files only” is on | A missing target is drawn as a faint unresolved node. |
| Tags | no, unless “Tags” is on | A tag node connects to notes containing that tag. |
| Orphans | yes, unless “Orphans” is off | Orphans are existing files with no incoming or outgoing links. Exclusion rules still apply. |

- Files matching the vault’s excluded-files patterns are omitted from the graph and from counts.
- A node’s display label is the file basename without `.md`; attachment names keep their extension. Tag nodes display the tag including `#`.
- The active/focused note is marked with the focused style so it can be found immediately in the graph.

### Edges

- Every resolved internal link from one file to another becomes an edge from the source to the target. Markdown links and wikilinks are equivalent.
- When both files link to each other, only one line is drawn to avoid a double line; the direction is still available to the graph. Attachments and unresolved targets can be edge endpoints when their filters are enabled.
- With “Tags” enabled, an edge connects each tag node to every file that uses the tag.
- The graph uses the vault’s link index; circular links are allowed and must not cause layout failure.

## 3. Visual appearance

### Nodes

- Nodes are circles. Diameter is derived from link weight: approximately `max(8, min(3 × sqrt(weight + 1), 30))` world units, multiplied by the “Node size” setting. Weight is the number of connections, including incoming and outgoing links; a local graph may weight nodes by depth.
- Node sizes are adjusted by an inverse square-root factor so circles remain readable while zooming out.
- Default fill is the theme’s muted graph-node colour. Type-based defaults:
  - focused/current file — accent/focused colour;
  - tag — green;
  - attachment — yellow;
  - unresolved target — faint neutral colour at about 50% opacity;
  - groups override these fills with their configured colour.
- Hovered or dragged nodes are highlighted with the accent colour and a thin accent ring drawn just outside the circle.
- Nodes are rendered above edges. Edges are clipped visually to the circle boundaries rather than drawn through the circles.

### Labels

- Every node has a name label centred beneath its circle. Base size is `14 + radius/4` pixels, wrapping at 300 world units.
- Labels scale with the graph but remain readable. Text fade is controlled by the “Text fade threshold” slider: opacity is computed from the log of the zoom level and the threshold. At the default setting, labels are fully visible at 100% zoom, fade below about 70%, and are effectively hidden at or below 50%.
- The hovered node and its immediate neighbours keep their labels fully visible. Hovering a node also pushes its label downward by a small offset so the node highlight ring is unobstructed.
- Text does not intercept pointer events; the circle does.

### Edges and arrows

- Edges are straight lines between the outer edges of the two node circles. Base stroke is about 1 world unit scaled by “Link thickness”; base opacity is about 0.2.
- Hovering a node raises the opacity and accent colour of only its incident edges. All unrelated edges remain faint, making the neighbourhood visible.
- Arrowheads are hidden by default. When enabled, a small triangular arrowhead is drawn at the target end. Arrow visibility fades in only above roughly 30% zoom, so distant overviews stay clean.
- Repeated reciprocal links are collapsed to one visible line, as noted above.

### Theme and contrast

- Graph colours are pulled from theme CSS tokens: background, line, text, focused node, tag node, attachment node, unresolved node, highlight, and arrow. The graph must re-read these tokens when the theme changes and must remain legible in both dark and light modes.
- The graph's canvas is transparent over the normal pane background. An independent implementation does not need to render an attribution watermark.

## 4. Layout and forces

- Node positions are determined by a force-directed simulation running independently of rendering. On first load, nodes are seeded near their connected neighbours (or on a ring when unconnected) and the simulation is allowed to settle.
- Nodes can be dragged; while dragged, a node is pinned under the pointer and the rest of the graph responds. Releasing unpins it and lets the simulation relax.
- The graph continues to react gently to link additions/removals and node changes. Large vaults should degrade gracefully by avoiding unnecessary relayout.

The Force controls expose these continuous parameters:

| Force | Default | Effect |
|---|---|---|
| Center force | low (about 0.1 on a 0–1 scale) | Pulls nodes toward the centre; higher values make a more compact, circular graph. |
| Repel force | 10 on a 0–20 scale | Pushes nodes apart; higher values spread nodes and reduce overlap. |
| Link force | high (about 1 on a 0–1 scale) | Pulls connected nodes together; controls how tight links feel. |
| Link distance | 250 (range 30–500) | Target separation between linked nodes in world units. |

- The UI may map these sliders through a nonlinear curve, but moving a slider right must monotonically increase that force, and “Restore default settings” must return to the default values above.
- The simulation must not explode or fix nodes off-screen after a filter change; removed nodes are dropped and newly shown nodes enter near their neighbours.

## 5. Interaction

### Hover

- Hovering a node highlights that node with an accent fill and ring, raises its connected edges to full opacity/accent, and keeps labels of the node and its neighbours visible.
- All other nodes and edges fade to lower opacity, but remain visible.
- For a resolved note/attachment node, a link-hover preview may be shown if the page-preview feature is enabled. Hovering an unresolved node or a tag does not open a file preview.
- Moving the pointer away restores the full graph. The pointer handles only the circle, not the label.

### Click and right-click

- Clicking a resolved note node opens that note using standard internal-link navigation: normal click opens in the current leaf; Ctrl/Cmd-click opens in a new tab; Ctrl/Cmd+Shift-click opens in a new split. The graph view remains available.
- Clicking an attachment node opens it in its appropriate viewer.
- Clicking an unresolved node attempts to open/create the missing note at that link path.
- Clicking a tag node opens Search with `tag:<tag>` pre-filled.
- Right-clicking a resolved node opens the normal file context menu (Open, Open to the right, Duplicate, Move, Rename, Delete, and other plugin actions). Right-clicking a tag searches for the tag.

### Pan and zoom

- Dragging empty space pans the graph smoothly with a little inertia. Panning does not move nodes in the simulation.
- Mouse wheel zooms in/out around the pointer when zooming in and around the viewport centre when zooming out. Zoom is factored by 1.5 per 120-wheel units and is clamped to roughly 1/128–8× (about 0.8%–800%).
- Keyboard: arrow keys pan; Shift+arrow pans faster; `+`/`-` zoom around the centre. Keyboard input is active only when the graph pane owns focus and no text field is focused.
- Node positions and graph settings are view state. Reopening a graph should preserve filters/settings; zoom may be restored. Switching the local graph’s source note resets the viewport to centre the new local graph.
- On touch devices, one-finger drag pans and two-finger pinch zooms; tapping a node opens it.

## 6. Controls panel

A floating, scrollable settings panel sits at the upper-right of the graph:

- It is about 240 px wide, has rounded corners and a subtle shadow, and is collapsible to a small cog button.
- The header exposes a close/X button and, when open, a button to restore default settings.
- Sections are collapsible and start collapsed: **Filters**, **Groups**, **Display**, **Forces**. Local graph adds its depth controls inside Filters.
- Changes take effect immediately and are persisted per graph view or per local-graph tab.
- A global graph also exposes an **Animate** button (time-lapse); local graph tabs do not.

### Filters

| Control | Default | Behaviour |
|---|---|---|
| Search files | empty | Filters nodes by file name/path using Obsidian-style search syntax. An empty query shows all. |
| Depth (local only) | 1 | Integer slider 1–5; includes notes this many link hops from the active note. |
| Neighbor links (local only) | off | Also draws links between neighbours in the visible set. |
| Incoming links | on | Include backlinks in the local neighbourhood. |
| Outgoing links | on | Include outgoing links in the local neighbourhood. |
| Tags | off | Show tag nodes and tag edges. |
| Attachments | off | Show non-note supported files as nodes. |
| Existing files only | off | Hide unresolved link targets. |
| Orphans | on (global) | Show files with no incoming or outgoing links. |

- The search box supports the same general query operators as the vault search, including file/path/tag/property terms where available.
- The filter query is applied with a short debounce and displays a loading indicator while scanning a large vault.

### Groups

- “New group” adds a row containing a query field and a colour swatch.
- Typing a search query in a row colours every matching node with that group’s colour. Groups are evaluated in order; the first matching coloured group wins.
- Clicking the swatch opens a colour picker. A new group starts with a generated distinct colour.
- Rows can be dragged to reorder them; the order controls priority.
- Each row has a delete button. Deleting the last group removes all group colouring.
- Group colours override node-type colours, but hover highlight still takes precedence.

### Display

| Control | Default | Range | Behaviour |
|---|---|---|---|
| Arrows | off | toggle | Draw direction arrowheads at target ends when zoomed in. |
| Text fade threshold | 0 | -3 to 3, step 0.1 | Changes the zoom level at which labels fade in/out. |
| Node size | 1 | 0.1–5 | Multiplies node radius. |
| Link thickness | 1 | 0.1–5 | Multiplies edge width. |
| Animate (global only) | — | button | Starts a time-lapse reveal. |

### Forces

- The four sliders described in §4 are exposed here, with tooltips explaining each effect.
- There is no separate “reheat” control in the UI; dragging a node or changing a slider replays the simulation enough to visibly settle.

### Time-lapse animation

- Available only in the global graph.
- Replays the graph by revealing nodes and their links in chronological order of file creation time. The motion should be smooth enough to see clustering over time, and the user can stop it by leaving the view or starting a new animation.
- Time-lapse does not permanently alter filters or graph settings.

## 7. Local graph specifics

- The source is the active note at the time the local graph is opened or the linked file for a pinned local graph.
- A local graph with no active note shows an empty graph.
- Nodes included are the source, its direct and transitive neighbours up to the depth limit, and (when “Neighbor links” is on) the links between those visible neighbours.
- The active note is always included and styled as focused.
- A local graph tab displays “Local graph”, or “Graph of <note>” when it is bound to a specific file.
- A local graph persists its depth and force settings with the tab; switching source files recentres the view.

## 8. Acceptance checklist

- Global graph shows all non-attachment notes by default, with orphans, unresolved targets, and no tags/attachments until those filters are enabled.
- Node size increases monotonically with degree and respects the Node size slider.
- Hovering a node highlights its incident edges and immediate neighbours while dimming unrelated nodes.
- Clicking a note node opens it; Ctrl/Cmd-click opens a new tab. Right-clicking opens the file menu.
- Wheel zooms around the pointer; drag pans; arrow keys pan; zoom is clamped to 1/128–8×.
- The settings panel has Filters, Groups, Display, and Forces sections, and its reset button restores defaults.
- Color groups recolor matching nodes and can be reordered and deleted.
- A local graph respects depth 1–5, incoming/outgoing toggles, and neighbor-links off by default.
