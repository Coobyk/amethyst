# 12 — Canvas

Behavioural specification for the infinite 2D Canvas, based on Obsidian 1.16.2 desktop behaviour. The persistent file format is the open JSON Canvas format (`.canvas`). The implementation must make the behaviours below observable without copying Obsidian source or assets.

## 1. View model and persistence

- A canvas is a single `.canvas` file containing a JSON object with `nodes` and `edges` arrays. Unknown node/edge fields must be preserved on read/write so files remain forward-compatible.
- World coordinates are in pixels, top-left origin, x increasing right, y increasing down. Node `x`, `y`, `width`, and `height` are numbers and are rounded to whole units when edited.
- An open canvas owns a viewport (pan offset plus zoom) and an in-memory undo history. Content edits auto-save to the `.canvas` file; viewport position is workspace state and should restore when the file reopens.
- An empty canvas shows a subtle instruction message centred in the viewport explaining that the user can drag from the toolbar, hold Space to pan, and use Mod+scroll to zoom.

### Node record

| Field | Required | Meaning |
|---|---|---|
| `id` | yes | Unique node identifier within the canvas. |
| `type` | yes | `text`, `file`, `link`, or `group`. |
| `x`, `y` | yes | Top-left position in world units. |
| `width`, `height` | yes | Card size in world units. Minimum is 50 × 50. |
| `color` | no | Empty/default, preset `1`–`6`, or custom CSS hex colour. |
| `text` | text only | Markdown content of the text card. |
| `file` | file only | Vault-relative path to the note, canvas, or attachment. |
| `subpath` | file only, optional | Link fragment such as `#Heading`, `#^block-id`, or `#page=3`. |
| `url` | link only | Web address shown by the web page card. |
| `label` | group only | Group title. Defaults to “Untitled group”. |
| `background` | group only, optional | Vault image path used as the group background. |
| `backgroundStyle` | group only, optional | `cover` (default), `ratio`, or `repeat`. |

### Edge record

| Field | Required | Meaning |
|---|---|---|
| `id` | yes | Unique edge identifier. |
| `fromNode`, `toNode` | yes | IDs of the connected cards. |
| `fromSide`, `toSide` | yes | `top`, `right`, `bottom`, or `left`. Defaults to the side facing the opposite card. |
| `fromEnd`, `toEnd` | no | `none` or `arrow`. Default: `fromEnd = none`, `toEnd = arrow`. |
| `color` | no | Same colour model as nodes. |
| `label` | no | Optional text shown at the curve midpoint. |

- A node can have multiple edges on the same side.
- Deleting a node removes all edges attached to it.
- An edge pointing to a missing node must be dropped from the rendered view.
- Node z-order is dynamic: groups render behind their contents, and selecting a card brings it to the front. The file itself does not need to store an explicit z-index.

## 2. Card types, appearance, and default sizes

| Card | Content and behaviour | Default size |
|---|---|---|
| Text | Editable Markdown document. Renders headings, lists, links, code blocks, and embeds like a note. | 250 × 60 |
| Note / file | Preview or editor for a vault file. Markdown, canvas, image, audio, video, PDF, and other files use their normal viewer. | 400 × 400 |
| Media | Variant of the file card used when adding media from the vault. | 400 × 400 |
| Web page | Embedded browser frame displaying the URL, with the page title shown above the card. | 640 × 360 for HTTP(S) URLs; otherwise 400 × 400 |
| Group | Transparent, resizable region with a label. Contained cards move with the group. | 400 × 400 |

- Cards have a light surface, subtle border, themed radius, and a soft stationary shadow. Selected or focused cards use an accent border/shadow.
- A coloured card tint its border and a faint portion of its background. The colour palette is: empty, red, orange, yellow, green, cyan, purple, then a custom colour picker. Preset names map to the current light/dark theme’s accent palette; custom values are stored as hex.
- File, link, and group cards can show a name above the card. The setting “Show card names” has `always` (default), `hover`, or `never`.
- Card names are hidden below the zoom breakpoint (see §8).
- When a file card first loads an image or video, the card adjusts to the media’s natural aspect ratio while staying within its current width/height. An audio file card shrinks its height to the player’s natural height (approximately 42 px).
- A file card whose target is missing shows a warning icon and its stored path. Its context menu offers “Add note from vault”, “Swap file…”, and “Remove”.
- A text card rendered below the zoom breakpoint shows a placeholder rather than the full text preview. Placeholder content is not editable until zoomed in.

## 3. Creating content

### Floating card bar (bottom centre)

A rounded floating bar contains three icon buttons, left to right:

1. **Add card** — creates a text card.
2. **Add note from vault** — opens a vault file picker and creates a note card.
3. **Add media from vault** — opens a vault file picker restricted to media and creates a file card.

Each button supports both click and drag:

- **Click** places the new card at the centre of the visible viewport, centred on that point. The file picker still opens for note/media buttons.
- **Drag** shows a translucent temporary card outline following the pointer. Dropping inside the canvas creates the card at the drop position. Dropping outside the viewport cancels creation.
- Text cards created by click are selected and immediately enter text-edit mode.

### Gestures and menus

- **Double-click empty canvas**: create a text card centred on the pointer using the default text size, select it, and enter edit mode.
- **Right-click empty canvas**: open a context menu with:
  - Add card
  - Add note from vault
  - Add media from vault
  - Add web page
  - Create group
  - Undo / Redo when available
  - Paste (desktop)
  - Snap to grid, Snap to objects, Read-only toggles
- **Drag files from the file explorer or operating system** onto the canvas: create file cards at the drop point. Multiple files tile in a grid: 45 px gap, ten columns, default 400 × 400 cards. A dropped folder adds all supported files inside it, sorted by basename.
- **Drop plain text** on the canvas: create a text card containing that text.
- **Drop a URL** on the canvas: create a web page card.
- **Mod-drag on empty canvas** (or drag a blank marquee with the creation modifier) creates a card sized to the dragged rectangle; the default action can be configured as showing the creation menu, Add card, Add note, Add media, Web page, or Group.
- A new canvas file can also be created from the file explorer or command palette. It defaults to the vault root, current folder, or a configured folder according to the “Default location for new canvas files” setting.

## 4. Editing content

- **Text card**: double-click the card body or use “Edit” to enter in-place Markdown editing. The card keeps its size and scrolls when content overflows. Clicking outside the card or pressing Escape ends editing and returns to a rendered preview.
- **Note card**: double-click enters in-place note editing for Markdown files. Clicking outside ends editing. The embedded note uses the same editor and reading-preview behaviour as an ordinary note.
- **PDF card**: the embedded PDF viewer remains interactive. Its toolbar provides page navigation, search, zoom, sidebar, and a control to save the current page into the card’s `subpath`.
- **Web page card**: renders the web page inside the card. The label displays the page title. Double-clicking the label opens the URL in the system browser; Mod-clicking does the same. The context menu offers Change URL, Reload page, Open in browser, and Copy URL.
- **Group label**: double-click the group name to edit it in place. Enter or blur saves; Escape cancels. Empty labels fall back to “Untitled group”.
- **File card context actions**: Open, Edit, Swap file, Narrow to heading, Narrow to block, Convert to file (text cards), Zoom to selection, Remove, and Demo/duplicate actions as applicable.
- Editing is disabled in read-only mode.

## 5. Moving, resizing, duplicating, and arranging

### Moving

- Dragging a selected card body moves the whole selection. Dragging an unselected card selects it first and moves only that card.
- Moving a group also moves every card contained within the group’s bounds.
- Dragging a card into a group’s area adds it to that group; moving it outside removes it from the group.
- **Shift + drag** constrains movement to the dominant axis.
- **Alt-drag** (Windows/Linux) or **Option-drag** (macOS) duplicates the selection and moves the copies. The original selection stays in place.
- **Arrow keys** move selected nodes by the current grid spacing. **Shift + arrow** moves by five times that spacing.
- **Space** (or Ctrl on macOS) temporarily suppresses snapping while dragging.
- A selected card is brought visually to the front; the canvas redraws connected edges continuously during the drag.
- Pointer drag automatically pans the canvas when the pointer approaches within 30 px of a viewport edge, with bounded speed.

### Resizing

- Selected cards expose four edge handles and four corner handles. Hovering a handle changes the cursor to the corresponding resize cursor.
- Dragging an edge resizes one dimension; dragging a corner resizes both.
- Minimum card size is 50 × 50 world units.
- **Shift** during resize toggles the natural aspect-ratio constraint. For a single card the natural aspect ratio is the card’s starting width/height, or the image/video aspect ratio where known.
- **Space** suppresses snapping during resize.
- Double-clicking the right or bottom resize edge of a note card auto-fits the card to its content width or height.
- Resizing a card with a group selected resizes the whole group and scales contained cards proportionally.

### Multi-selection arrangement

When two or more cards are selected, a compact action bar appears above the selection’s bounding box:

- Remove, Set color, Zoom to selection, Create group.
- Align left / centre / right / top / middle / bottom.
- Distribute horizontal spacing / vertical spacing.
- Justify horizontally / vertically (stretches cards to the selection bounds).
- Arrange in a row / column / grid with consistent gaps.
- These operations apply to the selected cards and are single undoable steps.

## 6. Connections

- Hovering near any edge of a card reveals a filled circular connector at the midpoint of that edge. On touch devices, connectors are shown for the selected card.
- Dragging from a connector draws a temporary edge. Dropping on another card connects to its nearest side within a snap distance of 15 screen pixels.
- Dragging a new connection into empty space opens a creation menu at the pointer for:
  - Add card
  - Add note from vault
  - (When the source is a note card) headings, blocks, and linked files from that note
- Dragging an existing edge endpoint detaches that endpoint and lets it be dropped on another card; dropping in empty space deletes the edge. Dropping on the same card removes the edge.
- Clicking an edge selects it. A second click, double-click, or “Edit label” starts label editing. The label is centred on the curve and supports multiline text.
- Edge direction is configurable as **Nondirectional** (no arrows), **Unidirectional** (arrow at the target), or **Bidirectional** (arrows at both ends). The default is unidirectional.
- Edge context actions: Remove, Edit label, Follow connection (moves the viewport to the farther connected card), and colour controls.

### Edge rendering

- Edges are cubic Bézier curves between the centres of the chosen card sides, with endpoint offsets outward from the card edge. The control points sit 70–150 world units from each endpoint along the side normal, producing a smooth curve without sharp angles.
- Display stroke is approximately 2 px scaled with the viewport; hovered or selected edges thicken and take the accent colour.
- Each edge has a much wider invisible hit area (about 24 px) so thin curves remain easy to select.
- Arrowheads are filled triangles at the curve ends. They point along the curve tangent and scale with the zoom multiplier.
- An edge label sits at the curve midpoint in a rounded background pill, wraps at about 17 em, and scales with the zoom multiplier.

## 7. Selection, deletion, and clipboard

- Click a card or edge to select it alone.
- **Shift-click** toggles an item in the selection.
- **Shift-drag** on empty canvas creates an additive marquee selection.
- Dragging on empty canvas draws a marquee rectangle and selects intersecting cards (groups are selected when enclosed).
- **Mod+A** selects all cards.
- **Escape** clears the selection or exits editing.
- **Backspace/Delete** removes all selected cards and edges. Removing a card also removes its incident edges.
- Copy/paste and cut use an internal clipboard payload so copied cards/edges can be pasted into the same or another canvas with their relative geometry and connections preserved. Pasting places the group at the viewport centre.
- Pasting filesystem files creates file cards; pasting plain text creates a text card; pasting a URL creates a web-page card.
- Empty-canvas right-click and selection right-click include Cut, Copy, and Paste on desktop.

## 8. Navigation, zoom, and the dot grid

- **Pan**: drag empty canvas, hold Space and drag, drag with the middle mouse button, or right-drag on macOS with Ctrl. A dedicated pan layer cursor changes to grabbing while active.
- **Wheel**: by default, vertical wheel pans vertically and Shift+wheel pans horizontally. Mod+wheel and Space+wheel zoom. A setting can swap the default wheel action to zoom, in which case Mod+Shift+wheel pans.
- **Zoom** is logarithmic. Zoom in/out buttons change by 0.5 stops (about ×1.414 per click). The zoom range is clamped to approximately 6.25%–200% (2^-4 to 2^1).
- Zooming in anchors at the pointer when the gesture starts at a point; zooming out and button-based zooming anchor at the viewport centre.
- Zoom and pan are animated with short easing; direct drags respond immediately.
- **Reset zoom** returns to 100%. **Zoom to fit** fits all nodes with a 10% margin and never zooms above 100%. **Zoom to selection** fits the selected nodes.
- Keyboard: Shift+1 zooms to fit; Shift+2 zooms to selection; Space+drag pans; Space+scroll zooms.
- On macOS-style trackpad pinch, map pinch scale directly to logarithmic zoom.

### Dot grid

- The canvas background is filled with a dot pattern in a faint theme colour. Dot radius is 0.7 world units.
- Grid spacing changes with zoom to keep dots visually readable: 20 world units at normal zoom, 40 at roughly 50%, 80 at roughly 20%, and 160 below roughly 10%.
- The dot pattern moves with pan and scales with zoom. It is a background guide only and never intercepts pointer input.
- Cards at 100% zoom use the same grid spacing as the base snap unit.

### Viewport performance threshold

- When zoomed out below approximately 30.8% (2^-1.7), cards switch from full content to lightweight placeholders and labels are hidden. Editing a card forces its content to remain visible.
- Only cards near the viewport are mounted; offscreen cards are virtualized.

## 9. Snapping

- **Snap to grid** and **Snap to objects** are independent toggles, both off by default. They are available from the canvas settings menu and the empty-canvas context menu.
- Snap distance for object snapping is 15 screen pixels, converted to world units by dividing by the current scale.
- Object snapping aligns the dragged selection’s edges, centres, and corners with nearby cards’ corresponding points. It operates on both horizontal and vertical axes independently.
- Grid snapping rounds the selection’s top-left edge to the nearest current grid spacing, except along an axis already aligned by object snapping.
- While snapping is active, show accent-coloured guide dots and lines at the matched coordinates.
- Holding Space or the platform snap-suppression modifier (Alt on Windows/Linux, Ctrl on macOS) disables snapping for the current drag. **Shift** constrains the drag axis and also disables the corresponding snap axis.
- Arrow-key nudging uses the current grid spacing; Shift+arrow uses five grid steps. When grid snapping is enabled, a nudge first aligns the selection to the grid.

## 10. Controls, actions, and undo

### The floating controls

**Bottom card bar** (always available):

- Add card, Add note from vault, Add media from vault.
- The bar floats above the canvas at the bottom centre and hides during screenshot/export and while a context menu covers it.

**Upper-right control stack**:

- Canvas settings / read-only toggle.
- Zoom in, Reset zoom, Zoom to fit, Zoom out.
- Undo and Redo, disabled when the respective stack is empty.
- Canvas help (desktop), opening a reference dialog of pan, zoom, selection, creation, duplicate, snapping, delete, and undo shortcuts.

**Selection action bar** appears above the current selection and contains the applicable remove, colour, zoom, group, align, arrange, and edge actions.

### Read-only mode

- Read-only disables moving, resizing, creating, editing, connecting, recolouring, deleting, pasting, and undo/redo.
- Panning, zooming, selection, copying, and viewing remain available.

### History and saving

- Undo history keeps up to 100 canvas snapshots. Consecutive edits are grouped with a short debounce (about 250 ms) so typing does not produce one entry per keystroke.
- Undo/redo restores nodes, edges, colours, sizes, and topology. View changes such as pan and zoom are not history entries.
- Any structural or content edit requests a save to the `.canvas` file. Dragging and resizing only save at the end of the gesture.
- Locking a file in read-only should not overwrite the underlying document; the read-only flag is local view state.

### Export as image (desktop)

- Available from the canvas command palette and file pane menu.
- Offers full canvas or viewport-only export, zoom/resolution, show-logo, and privacy mode options.
- Empty canvases cannot be exported. The file name defaults to the canvas name plus `.png`.

## 11. Acceptance checklist

- Double-clicking empty canvas creates a selected 250 × 60 text card and focuses its editor.
- The bottom card bar can both click-add and drag-add cards; dropping the drag outside the canvas cancels.
- Dragging from a card edge midpoint shows a connector dot; releasing on another card creates a directed arrow edge by default.
- Edge labels are editable and remain centred on the curve; direction can be made nondirectional or bidirectional.
- Space-drag pans, wheel pans, Mod+wheel zooms; zoom stays within 6.25%–200%; zoom-to-fit works without exceeding 100%.
- Grid dots and snap guides remain aligned to world coordinates during pan/zoom.
- Multi-select supports Shift-click, marquee, Shift-drag marquee, arrow nudging, alignment, arrangement, duplicate-drag, and grouped deletion.
- Deleting a card removes its edges; deleting an edge leaves both cards.
- The `.canvas` file round-trips node/edge fields, including unknown fields, and restores the viewport on reopen.
