# 03 — Architecture

Blood package `amethyst` (`package.blood`, entry `amethyst.main`, src/*.blood):

| Module | Responsibility |
|--------|----------------|
| `app.blood` | `App` state, `Msg` enum, config boot, vault load, note open |
| `update.blood` | message handling, `root_draw` shell, key bindings |
| `theme.blood` | dark/light palette tokens and layout constants |
| `shell.blood` | chrome: ribbon, sidebar, tabs, right sidebar, overlays, status bar |
| `render.blood` | reading view, Live-Preview editor rendering, inline title |
| `editor.blood` | text model: insert/delete/undo, line model, click mapping |
| `markdown.blood` | block + inline parser (headings, lists, tasks, tables, math, code) |
| `search.blood` | fuzzy/token matching, search hits and snippets |
| `index.blood` | backlinks, outgoing links, tags, graph edges, word counts |
| `links.blood` | wikilink resolution and alias handling |
| `canvas.blood` / `canvas_view.blood` | `.canvas` JSON model, hit testing, rendering |
| `graph.blood` | graph layout and projection |
| `vault.blood` | filesystem: scan, read/write, create note/canvas, config |
| `sync.blood` + `git.blood` | HTTP sync API (`amethyst serve`) and git commits |
| `audio.blood`, `thumb.blood`, `importer.blood`, `frontmatter.blood`, `features.blood` | attachments, thumbnails, vault import, properties, templates/bookmarks/workspaces |

State is a single immutable `App`; UI is a retained `ui.View` tree re-rendered
per frame by `root_draw(s, v)`. Side effects are explicit via `ui.Cmds` and
`needs { std.sys.* }` capabilities.

## Data flow

keyboard/pointer → `ui` input event → `on_input`/`on_click` → `Msg` →
`update.handle` mutates state + autosaves → next frame redraws from `App`.
