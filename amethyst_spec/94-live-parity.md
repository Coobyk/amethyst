# 94 — Live Obsidian 1.16.2 measurements (reference)

Measured from a real Obsidian 1.16.2 Linux build running under Xvfb on the same
vault, window 1020x820, light theme (`--theme moonstone`) / dark (`obsidian`),
`Welcome.md` open, sidebar 297 px, ribbon hidden.

Landmarks (screen coords inside the 1020x820 window):

| Item | Obsidian | Amethyst (current) |
|---|---|---|
| Sidebar edge x | 297 | 290 |
| Tab strip bottom y | 50 | 40 |
| Status bar top y | 809 | 809 |
| h1 ink (Welcome) | 124–144 | 124–139 |
| h2 ink (Welcome to Amethyst) | 186–206 | 184–205 |
| paragraph 1 | 242–254 | 242–255 |
| callout title ink | 329–341 | 329–344 |
| callout body ink | 360–375 | 391–409 |
| bullet 1 / 2 / 3 | 495 / 522 / 548 | 490 / 524 / 560 |
| ordered 1 | 599 | 596 |
| code block text | 728 | 749 |

Sidebar: 3 tabs (files, search, bookmark) top-left + collapse button at right;
icon-only explorer action row (new, folder, sort, collapse, …), no sort text;
29 px row pitch; file rows start 4 px from the left edge.

Chrome: window control cluster `⌄ ▣ ─ □ ✕`; view header has a book icon and `⋯`;
status bar shows `1 backlink ✎ ⚙` (no word/character counts).

Colours (light): canvas #ffffff, sidebar #f6f6f6, border #e4e4e4, text #222222,
muted #5c5c5c, accent #8a5cf5, callout bg #e6f0fc.
Colours (dark): canvas #1c1c1c, sidebar #282828, border #333333, text #dadada,
accent #8a5cf5.

Settings: rendered as a separate window (title bar `Settings - <vault> - Obsidian 1.16.2`),
search field in the left column, nav sections "Options" (General, Appearance,
Interface, Editor, Files and links, Hotkeys, Keychain, Core plugins, Community
plugins) and "Core plugins" (Backlinks, Canvas, Command palette, Daily notes,
File recovery, Note composer, Page preview, Quick switcher, Sync, Templates).

Measured similarity (330x265 RGB, same window):
light Welcome 94.0 %, dark Welcome 95.4 %, graph 95.9 %, settings 85.7 %, Long note 94.3 %.
