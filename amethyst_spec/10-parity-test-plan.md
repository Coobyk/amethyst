# 10 — Parity test plan

Every check runs from the repo root with
`BLOOD_CC="$PWD/tools/bloodcc" ~/.blood/toolchains/v0.0.22/blood test`
(headless, 71 tests) or against the real app render (see `assets/screenshots/`).

| Area | Check | Evidence |
|------|-------|----------|
| Shell | 44 ribbon, 300 sidebar, 40 tab strip/header, 700 line width | `05-theme-tokens.md`, headless render test |
| Tabs | active tab primary bg, 10px top radius, close on active, `+` new tab | headless tests, `03-tabs.png` |
| File explorer | folders-first, 25px rows, 16/level indent, collapse keeps folder row | `tree_rows` tests, screenshots |
| Status bar | right-aligned: backlinks, properties, mode icon, words, chars | `status counts` tests |
| Reading view | read-only; typing does nothing | `typing in reading view does nothing` |
| Editing view | default Live Preview; 700px column, 32 margin; headings H1–H6 | `06-editor.md`, screenshots |
| Quick switcher | Ctrl+K/Ctrl+O; recents first, fuzzy filter, Enter opens | `quick switcher` tests |
| Command palette | Ctrl+P; category-filtered, pinned/recent | `08-command-palette.md` |
| Search | Ctrl+Shift+F; tokens + operators; snippet results | `11-search.md` |
| Keyboard | Ctrl+E read/edit toggle, Ctrl+W close tab, F2 rename, Ctrl+, settings | `09-keyboard.md` |
| Canvas | double-click card (250×60), drag, port connect, zoom 6.25–200%, edge ids round-trip | canvas tests |
| Graph | nodes/edges, hover, zoom clamp, settings panel | `13-graph.md` |
| Right sidebar | Backlinks / Outline / Properties tabs, collapsed by default | right sidebar test |
| Files | Untitled naming, rename validation, attachments scanned + listed | files tests, `vault.walk` |
| Sync | `amethyst serve` 401 w/o token, manifest/get/put | sandbox E2E |
| Packaging | Linux tar.gz, Windows zip/setup/MSI, APK | CI artifacts |

Known gaps are listed in `PARITY.md` at the repo root.
