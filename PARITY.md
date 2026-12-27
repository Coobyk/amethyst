# Parity report — Amethyst vs the Obsidian interaction model

Clean-room port: the behaviour was specified in [`amethyst_spec/`](amethyst_spec/)
by a dirty room that analysed Obsidian 1.16.2, and implemented by clean-room
agents from the spec only. No Obsidian source or assets are in this repo.

Verified with: `BLOOD_CC="$PWD/tools/bloodcc" ~/.blood/toolchains/v0.0.22/blood check`
and `... blood test` → **205 passed**.

## Ported and verified

| Feature | Evidence |
|---------|----------|
| Shell: 44px ribbon, 300px resizable sidebars (min 200 / 80%), 40px tab strip + view header, 700px line, floating status bar, vault footer with switcher menu + manage-vaults dialog | headless tests + screenshots |
| File explorer: folders-first, sort modes (name/modified/created × asc/desc, numeric-aware), filter, collapse-all, auto-reveal, keyboard nav, multi-select, drag/drop move, inline rename, context menu, indent guides | explorer tests |
| Tabs: active ears/radius, drag reorder, drag-to-split, tab list menu, overflow with scroll, stacked mode, reopen closed (Ctrl+Shift+T), empty new tab | tab tests |
| Theme: dark `#1C1C1C`/`#282828`, light `#fff`/`#f6f6f6`, accent `#8a5cf5`, radii, type scale, field text colours | `src/theme.blood` vs `05-theme-tokens.md`, screenshots |
| Editor: Live Preview default, heading sizes, 700/32 column, inline title, list continuation, auto-pair, checkboxes, line ops, find/replace, heading folding, typed properties (checkbox/tag pills), click-to-copy code | editor tests |
| Reading view is read-only | tests |
| Quick switcher (Ctrl+O): recents-first, aliases, create row, Tab completion, hover, highlight spans | tests |
| Command palette (Ctrl+P): category groups, pins/recents, score-ranked search, hotkey hints, row padding | tests |
| Search (Ctrl+Shift+F, docked tab): operators (`path: file: content: tag: task:`), phrases, regex, OR/grouping, line/block/section, properties, match-case, explain, recents, copy results, per-file grouping | search tests |
| Canvas: full JSON Canvas schema round-trip, cards (text/file/media/link/group), drag/resize/snap, marquee multi-select, connect, drag-create, edge labels/curves, undo/redo, clipboard, wheel pan/zoom, in-place text editing, zoom-to-fit, chrome | canvas tests |
| Graph: force simulation + sliders, colour groups, filters (tags/attachments/orphans/existing), local depth, zoom 1/128–8× | graph tests |
| Right sidebar: Backlinks (grouped, filter, Link), Outline (collapsible, cursor-follow, jump), Properties, All properties | right-sidebar tests |
| Keyboard: full chapter-09 map (Ctrl+B bold, Ctrl+T/W/1–9, Alt+←/→, Ctrl+F/H, Ctrl+E, F1/F2, etc.) | keyboard tests |
| Dialogs/menus: scrimmed modals, context menus everywhere, settings (6 categories incl. Hotkeys/Core plugins/About), toasts, PDF export, vault manager | tests + screenshots |
| Attachments: inline image embeds with size suffixes, lightbox, audio controls, video/PDF cards, attachment viewer tab | attachment tests |
| Files: Untitled naming, rename validation (inline + dialog), link updates, trash on delete, wikilinks/aliases | file tests |
| Sync (`amethyst serve` + git commits), packaging (Linux, Windows, Android) | CI / earlier E2E |

## Known gaps

- Split panes support multi-pane ratios and mixed (nested) axes; arbitrary deeper nesting is simplified to a flat per-pane axis list.
- Global search opens as a docked workspace tab; the old overlay code is still present but unreachable.
- Search `\\regex\\` is a small built-in matcher (no groups/backrefs).
- Canvas and media viewers remain lightweight (no native video/PDF controls).
- Mobile layout is basic.
