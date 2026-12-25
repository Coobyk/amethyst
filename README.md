<img src="assets/icon.svg" width="64" height="64" alt="">

# Amethyst

A fast, offline, local-first Markdown studio for Linux, written in [Blood](https://blood-lang.org).
Amethyst is a desktop rewrite of the Obsidian idea: your notes are plain `.md` files in a folder
you own, with links, graph, canvas, math and a WYSIWYG reading view — no plugins, no network, no
telemetry.

## Features

- **Obsidian-style workspace** — a tab strip with vault name in the title bar, a left icon ribbon,
  a collapsible file explorer, a centred reading/editing column, a right sidebar for backlinks,
  tags and outline, and a status bar. Dark and light palettes mirror Obsidian's defaults.
- **Lucide icons** — every UI icon is a real [Lucide](https://lucide.dev) icon flattened into
  vector polylines and drawn natively on the GPU canvas (no font-glyph fallbacks).
- **Obsidian typography** — **Geist** for the interface, **JetBrains Mono** for code, and
  **Latin Modern Math** (the default LaTeX math font) for equations. Fonts are bundled under
  [`assets/fonts/`](assets/fonts) and registered at startup (override with `AMETHYST_FONT_DIR`).
- **Smooth interactions** — animated hover/active states, spring FLIP layout when the sidebar
  toggles, fading dialogs, and a responsive graph with hover highlights.
- **Vaults as folders** — open or create any directory; every note is a plain `.md` file.
- **Editor modes** — `Reading` (rendered WYSIWYG view), `Editing` (raw Markdown editor), and
  `Split` (both side by side). Toggle with `Ctrl+E` or the header buttons. Typing while in Reading
  view automatically switches to Editing.
- **Markdown** — CommonMark-style blocks and GFM extras: headings, paragraphs, nested bullet and
  numbered lists (numbers preserved), task lists (click to toggle), code fences, blockquotes,
  multi-line callouts (`> [!note] Title`), tables, horizontal rules,
  bold/italic/strikethrough/highlight, inline code, links.
- **Knowledge graph** — `[[wikilinks]]`, `![[embeds]]`, Markdown links, backlinks, tags with counts,
  outline, and a force-directed graph view with node labels, degree-sized nodes, hover highlights,
  scroll/double-button zoom, and click-to-open.
- **Canvas** — reads and writes Obsidian-compatible `.canvas` JSON (text cards, file cards, edges),
  with an in-app card editor.
- **LaTeX + Typst math** — `$inline$`, `$$block$$`, ```` ```math ````, ```` ```latex ```` and
  ```` ```typst ```` blocks render through a built-in Unicode math typesetter (fractions, roots,
  superscripts/subscripts, Greek letters and common operators).
- **Quick switcher, search, command palette** — `Ctrl+P`, `Ctrl+Shift+F`, `Ctrl+K`. Results are
  ranked by recency and fuzzy match, support `↑`/`↓`/`Enter`, and the palette filters as you type.
- **Editor comfort** — undo/redo (`Ctrl+Z` / `Ctrl+Shift+Z`), auto-save on every edit (git
  snapshots on `Ctrl+S` or tab switch), and `[[` wikilink autocomplete with keyboard selection.
- **File management** — rename, delete and new-folder from the explorer and command palette;
  renaming a note updates `[[wikilinks]]` that point to it, and empty folders appear in the tree.
- **Obsidian interactions** — type in Reading view to jump straight into Editing, click a wiki link
  to open or create a note, toggle tasks inline, dirty indicators in the tab and file tree,
  backlinks / outgoing links / tags / outline in the right sidebar.
- **Properties** — YAML frontmatter is shown as an Obsidian-style property list in Reading view and
  the right sidebar, with add / edit / remove dialogs.
- **Daily notes** — the ribbon calendar button (or command palette) opens or creates
  `Daily/YYYY-MM-DD.md`, using `Templates/Daily.md` when present.
- **Templates** — Markdown files in `Templates/`; insert any template with `{{title}}`, `{{date}}`
  and `{{time}}` substitution.
- **Bookmarks** — bookmark/unbookmark the current note from the toolbar; bookmarks appear in the
  right sidebar and persist in `~/.config/amethyst/bookmarks.conf`.
- **Split panes & workspace layouts** — split the workspace into side-by-side or stacked panes with
  their own tabs; save and restore named layouts (panes, tabs, active tab, cursor positions, mode
  and sidebars).
- **Version history (git)** — each save snapshots the vault in git; the history panel lists a note's
  commits and can restore any version.
- **Self-hosted tailnet sync** — run
  `AMETHYST_SYNC_VAULT=/path/to/vault AMETHYST_SYNC_PORT=8737 AMETHYST_SYNC_TOKEN=secret amethyst serve`
  on one machine, then open the ribbon refresh icon → **Sync**, enter `http://<tailnet-ip>:8737`
  and the shared token. Two-way sync covers notes, canvases **and attachments**; newer files win
  conflicts. Sync is wrapped in git commits (`Sync: pre-sync local snapshot`, `Sync: pulled N, pushed M`,
  `Sync: received <file>` on the server), and if the vault repo has a git remote it runs
  `git pull --rebase --autostash` + `git push` afterwards. Plain HTTP — keep it on your tailnet.
- **Inline images & media attachments** — image embeds (`![[pic.png]]`, `![alt](path)`) are
  decoded and rasterized inline on the canvas; audio embeds (`![[clip.mp3]]`) render as media cards
  with **Play/Stop** controls that play in-app through `ffmpeg`'s ALSA output; video embeds open
  in the system player via `xdg-open`.
- **Import** — copy an Obsidian vault or Markdown folder (notes, canvases, attachments) into a new
  vault. Obsidian's `.obsidian/` internals are skipped.
- **Offline by default** — no HTTP dependency, no analytics, no telemetry, no network code.

## Build

Requires the [Blood](https://blood-lang.org) toolchain (0.0.20+) and Clang 19+ with the Linux UI
dependencies (`wayland-client`, `xkbcommon`, `xcb`, Vulkan driver, `wgpu-native` v29, FreeType,
HarfBuzz, Fontconfig).

```sh
blood pkg lock
blood test
blood build -o amethyst
```

On this machine Clang 21 disables GNU inline assembly, which the `pkg/ui` Linux shell needs. A tiny
compiler wrapper re-enables it:

```sh
BLOOD_CC="$PWD/tools/bloodcc" blood test
BLOOD_CC="$PWD/tools/bloodcc" blood build -o amethyst
```

To actually open a window, the Linux `pkg/ui` shell also needs `wgpu-native` v29 (headers and
`libwgpu_native`) and Vulkan plus the Wayland/X11 dev libraries. Point `BLOOD_CC` at your own
wrapper that adds the `wgpu-native` include/library paths (see `pkg/ui/README.md`) if they are not
installed in `/usr/local`. The test suite runs fully headless and needs none of the GPU pieces.

## Run

```sh
./amethyst
```

On first launch Amethyst shows a welcome screen: enter a vault folder path to open or create, or
import an existing Obsidian vault. Configuration lives in `~/.config/amethyst/config.conf`.

### Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+P` | Quick switcher |
| `Ctrl+Shift+F` | Search the vault |
| `Ctrl+K` | Command palette |
| `Ctrl+N` | New note |
| `Ctrl+S` | Save current note |
| `Ctrl+E` | Cycle Reading → Editing → Split |
| `Ctrl+B` | Toggle sidebar |
| `Ctrl+G` | Graph view |
| `Esc` | Close overlay |

## Screenshots

| Dark reading view | Graph view |
|---|---|
| ![Dark reading view](screenshots/dark_reading.png) | ![Graph view](screenshots/dark_graph.png) |

More in [`screenshots/`](screenshots): light reading view, source editing view, quick switcher.

## Project layout

| Path | Purpose |
|---|---|
| `src/markdown.blood` | Markdown block + inline parser |
| `src/mathrender.blood` | LaTeX / Typst to Unicode math typesetter |
| `src/links.blood` | Wikilink, embed, tag extraction and resolution |
| `src/index.blood` | Backlinks, tags, graph edges, word counts |
| `src/search.blood` | Full-text search and fuzzy quick-switcher scoring |
| `src/vault.blood` | Vault scanning, file I/O, config persistence |
| `src/canvas.blood` | `.canvas` JSON parse/encode and card model |
| `src/importer.blood` | Obsidian/Markdown vault import |
| `src/editor.blood` | Text-editing operations, wrapping, cursor math |
| `src/theme.blood` | Dark and light palettes |
| `src/fonts.blood` | Geist / JetBrains Mono / Latin Modern Math registration |
| `src/icons.blood` | Lucide icons flattened to vector polylines |
| `src/graph.blood` | Force-directed graph layout and projection |
| `src/render.blood` | WYSIWYG preview and source editor rendering |
| `src/shell.blood` | Sidebar, tabs, graph, canvas, overlays, status bar |
| `src/app.blood` | Application state, vault lifecycle, config |
| `src/update.blood` | Message handling and root view |
| `src/main.blood` | Entry point (`ui.app.run`) |

## Tests

```sh
BLOOD_CC="$PWD/tools/bloodcc" blood test
```

The suite covers the Markdown parser, inline spans, link/tag extraction, link resolution and
backlinks, fuzzy search and full-text search, LaTeX/Typst math rendering, `.canvas` round-trips,
the graph/tag index, editor operations and cursor math, vault import, and headless UI smoke tests
that render the preview/editor and exercise quick switcher, search and saving.

## Android

The Android port lives in the `android_app` workspace member (`blood` + `ui.android` NativeActivity
host). It runs the same UI and vault engine as the desktop app in a single `libapp.so`, with fonts
packaged as APK assets and the vault stored under the app's private `files/AmethystVault` folder.

```sh
# libapp.so for arm64-v8a (needs ANDROID_NDK_HOME pointing at NDK r27+)
cd android_app
blood build amethyst_android.android_main --emit cdylib --target android-arm64 -o libapp.so
# package + sign a debug APK (needs Android build-tools 35, platform 35 and a JDK)
./build_apk.sh
adb install -r amethyst.apk
```

`build_apk.sh` runs `aapt2 link`, adds `lib/arm64-v8a/libapp.so`, zip-aligns and signs with the
debug keystore. Only Linux/desktop tooling is used to build the APK.

## Credits

- [Geist](https://vercel.com/font) by Vercel — SIL Open Font License 1.1
- [JetBrains Mono](https://www.jetbrains.com/lp/mono/) — SIL Open Font License 1.1
- [Latin Modern Math](https://www.gust.org.pl/projects/e-foundry/lm-math) — GUST Font License
- [Lucide](https://lucide.dev) icons — ISC License

## Privacy

Amethyst only reads and writes files inside the vault you choose and its own config file. It makes
no network connections and collects no telemetry.
