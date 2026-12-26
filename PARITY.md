# Parity report — Amethyst vs the Obsidian interaction model

Clean-room port: the behaviour was specified in [`amethyst_spec/`](amethyst_spec/)
by a dirty room that analysed Obsidian 1.16.2, and implemented by clean-room
agents from the spec only. No Obsidian source or assets are in this repo.

Verified with: `BLOOD_CC="$PWD/tools/bloodcc" ~/.blood/toolchains/v0.0.22/blood check`
and `... blood test` → **71 passed**.

## Ported and verified

| Feature | Evidence |
|---------|----------|
| Shell (44px ribbon, 300px sidebars, 40px tab strip + view header, 700px line, status bar bottom-right) | headless tests + screenshots in `amethyst_spec/assets/screenshots/` |
| File explorer (folders-first, 25px rows, 16px indent, collapse keeps row, sort, filter, actions) | `tree_rows` / explorer tests |
| Tabs (10px top radius active tab, close on active, `+`, Ctrl+W close) | tests |
| Theme tokens (dark `#1C1C1C`/`#282828`, accent `#8a5cf5`, light `#fff`/`#f6f6f6`, radii, type scale) | `src/theme.blood` vs `05-theme-tokens.md` |
| Editor: Live Preview default, heading sizes, 700/32 column, inline title, blocks | `06-editor.md`, tests, screenshots |
| Reading view is read-only | `typing in reading view does nothing` test |
| Quick switcher (Ctrl+K/Ctrl+O), command palette (Ctrl+P), search | tests + review |
| Canvas: cards, drag, port connect, zoom 6.25–200%, schema round-trip incl. edge ids/colors/sides | canvas tests |
| Graph view + settings panel, zoom 1/128–8× | review |
| Right sidebar tabs (Backlinks / Outline / Properties), collapsed by default | right sidebar test |
| Files: Untitled naming, rename validation, attachments scanned, wikilinks | tests |
| Sync (`amethyst serve` + git commits) | sandbox E2E: 401 without token, manifest/get/put OK |
| Packaging: Linux tar.gz, Windows zip + setup.exe + MSI, Android APK | CI runs |

## Known gaps (accepted for now)

See `amethyst_spec/92-review-spec.md` and `93-review-visual.md` for the full list.
Main ones: context menus, in-note find/replace, folding, canvas multi-select/snap/undo,
graph force controls animation, rename updating non-wikilink links, trash/move,
attachment media viewer, settings/search dialogs styled close to Obsidian,
narrow-window drawers, tab ears, and some key conflicts (Ctrl+B / Ctrl+K / Ctrl+T).
