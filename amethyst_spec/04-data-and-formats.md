# 04 — Data and formats

## Vault

A plain folder; Amethyst never renames or hides user files (`.`-prefixed and
`node_modules`/`target` are skipped while scanning).

```
<vault>/
  Note.md             Markdown (YAML front-matter optional)
  Board.canvas        JSON Canvas (Obsidian-compatible)
  assets/…            images, audio, pdf (any extension)
  .obsidian/          ignored
```

## Config

`~/.config/amethyst/config.conf`, one `key=value` per line:
`vault`, `theme` (dark|light), `last_note`, `mode` (1 Source, 2 Split,
3 Preview), `sidebar` (1|0), `sync_url`, `sync_token`.

## Canvas JSON

`{"nodes":[{"id","type","text","file","x","y","width","height", "color?","subpath?","url?"}],
"edges":[{"id","fromNode","toNode","label?","color?","fromSide?","toSide?","fromEnd?","toEnd?"}]}`
Node `type` ∈ text | file | link | group.

## Markdown

CommonMark-ish blocks: headings, paragraphs, bullets (nested), ordered lists,
task lists, blockquotes, callouts (`> [!note] title`), fenced code, math
(`$$…$$`), tables, horizontal rules, front-matter properties.
Inline: `**bold**`, `*italic*`, `~~strike~~`, `==highlight==`, `` `code` ``,
`[[wikilink|alias]]`, `![[embed]]`, `[text](url)`, `$math$`, `#tag`.

## Sync API

`amethyst serve` (HTTP, port from `AMETHYST_SYNC_PORT`, token from
`AMETHYST_SYNC_TOKEN`): `POST /manifest {token}`, `POST /get {path,token}`,
`POST /put {path,content:[u8],token}`.
