# 02 — Overview

Amethyst is a local-first Markdown and Canvas note app written in Blood (a systems
language). It is an independent clean-room reimplementation of Obsidian's
desktop interaction model (see `00-README.md` for the two-room process).

## Goals

- Open a folder ("vault") of plain `.md` files and edit them with Live Preview
  or a rendered Reading view.
- A file explorer, tabs, quick switcher (Ctrl+K/Ctrl+O), command palette
  (Ctrl+P), search, graph view, canvas boards, backlinks/outline/properties.
- Keyboard-first: every primary action has a shortcut and focus is predictable.
- Works fully offline; optional git-versioned sync over a private network.

## Non-goals

- Plugin API / third-party themes (out of scope for this port).
- Obsidian Sync/Publish services; account systems; telemetry.
- Binary-compatible plugin ecosystem.

## Target users

People who keep a folder of Markdown notes and want Obsidian-like ergonomics
without a proprietary runtime.
