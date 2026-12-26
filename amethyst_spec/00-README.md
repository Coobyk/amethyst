# Amethyst — clean-room specification

This directory is the **specification** for rebuilding Amethyst (a local-first Markdown/Canvas notes app in Blood) so that it feels like Obsidian.

## How this was produced (two rooms)

- **Dirty room** (agents with access to a downloaded/unpacked Obsidian 1.16.2): studied how Obsidian behaves
  and wrote the chapters below. No Obsidian code or assets are copied into this repository — only behavioural
  descriptions and design measurements.
- **Clean room** (agents that only read this directory + the Amethyst source): rebuild the UI/UX from these
  chapters. They must not open Obsidian's unpacked files.

## Chapters

| File | Covers |
|------|--------|
| `01-layout.md` | Window regions, sidebar sizing, pane splits |
| `02-file-explorer.md` | File tree behaviour, header, selection, naming |
| `03-tabs.md` | Tab strip geometry, active/inactive, close/new, overflow |
| `04-status-bar.md` | Status bar contents and ordering |
| `05-theme-tokens.md` | Dark/light palette, radii, type scale, measurements |
| `06-editor.md` | Editing view (Live Preview), inline title, properties, blocks |
| `07-quick-switcher.md` | Quick switcher layout, matching, sorting, keyboard |
| `08-command-palette.md` | Command palette layout, filtering, command list |
| `09-keyboard.md` | Default key bindings and focus rules |
| `10-dialogs-menus.md` | Modals, context menus, notices |
| `11-search.md` | Search view, results, snippets |
| `12-canvas.md` | Canvas cards, connections, pan/zoom, controls |
| `13-graph.md` | Graph view styling and interaction |
| `14-right-sidebar.md` | Backlinks, Outline, Properties |
| `15-files.md` | Vault/folder ops, renaming, links, attachments resolution |
| `16-attachments.md` | Image / audio / video / PDF embeds |

## Ground rules for the clean room

1. Build from these documents and the existing Amethyst logic (vault, markdown parser, editor model, sync, index).
2. Match the numbers (sizes, colours, spacing) from `05-theme-tokens.md` unless a chapter says otherwise.
3. Every interactive element must respond to keyboard and pointer the way its chapter describes.
4. Verify with the headless UI tests and real renders; record what was verified.
