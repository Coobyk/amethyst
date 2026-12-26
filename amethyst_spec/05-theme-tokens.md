# 05 — Theme tokens

Exact default dark and light values from Obsidian 1.16.2, plus the size,
radius, typography and elevation scales. These are the defaults for a fresh
vault (no custom theme, no CSS snippets, default accent).

## Default accent

| Token | Value |
|---|---|
| `--accent-h` | **258** |
| `--accent-s` | **88%** |
| `--accent-l` | **66%** |
| `--color-accent` | `hsl(258, 88%, 66%)` ≈ **#8a5cf5** |

Both themes derive their accent ramp from these three numbers:

| Ramp | Dark | Light |
|---|---|---|
| `--color-accent` | hsl(258, 88%, 66%) #8a5cf5 | hsl(258, 88%, 66%) #8a5cf5 |
| `--color-accent-1` | hue −3, sat ×1.02, light ×1.15 → hsl(255, 89.76%, 75.9%) #a68af9 | hue −1, sat ×1.01, light ×1.075 → hsl(257, 88.88%, 70.95%) #9873f7 |
| `--color-accent-2` | hue −5, sat ×1.05, light ×1.29 → hsl(253, 92.4%, 85.14%) #c5b6fc | hue −3, sat ×1.02, light ×1.15 → hsl(255, 89.76%, 75.9%) #a68af9 |

## Neutral base scale

The whole UI is built from one 12-step neutral ramp per theme.

| Token | Dark | Light |
|---|---|---|
| `--color-base-00` | `#1C1C1C` | `#ffffff` |
| `--color-base-05` | `#212121` | `#fcfcfc` |
| `--color-base-10` | `#232323` | `#fafafa` |
| `--color-base-20` | `#282828` | `#f6f6f6` |
| `--color-base-25` | `#2e2e2e` | `#efefef` |
| `--color-base-30` | `#333333` | `#e4e4e4` |
| `--color-base-35` | `#3f3f3f` | `#dadada` |
| `--color-base-40` | `#555555` | `#bdbdbd` |
| `--color-base-50` | `#666666` | `#ababab` |
| `--color-base-60` | `#999999` | `#707070` |
| `--color-base-70` | `#b3b3b3` | `#5c5c5c` |
| `--color-base-100` | `#dadada` | `#222222` |

`--mono-0` / `--mono-100` are pure black/white in dark and pure white/black in
light. `--mono-rgb-0/100` mirror those as RGB triples.

## Semantic colours (text, callouts, highlights)

| Token | Dark | Light |
|---|---|---|
| red | `#fb464c` | `#e93147` |
| orange | `#e9973f` | `#ec7500` |
| yellow | `#e0de71` | `#e0ac00` |
| green | `#44cf6e` | `#08b94e` |
| cyan | `#53dfdd` | `#00bfbc` |
| blue | `#027aff` | `#086ddd` |
| purple | `#a882ff` | `#7852ee` |
| pink | `#fa99cd` | `#d53984` |

Error = red, warning = orange, success = green.

## Background, text, border and selection tokens

| Token | Dark | Light |
|---|---|---|
| `--background-primary` (editor/panes) | `--color-base-00` `#1C1C1C` | `--color-base-00` `#ffffff` |
| `--background-primary-alt` (code blocks) | `--color-base-10` `#232323` | `--color-base-10` `#fafafa` |
| `--background-secondary` (sidebars, ribbons, title/tab strip, status bar) | `--color-base-20` `#282828` | `--color-base-20` `#f6f6f6` |
| `--background-secondary-alt` | `--color-base-30` `#333333` | `--color-base-05` `#fcfcfc` |
| `--background-modifier-form-field` | `--color-base-25` `#2e2e2e` | `--color-base-00` `#ffffff` |
| `--background-modifier-hover` | 6.7% white (oklch) | 6.7% black (oklch) |
| `--background-modifier-active-hover` | 10% accent | 10% accent |
| `--background-modifier-border` | `--color-base-30` `#333333` | `--color-base-30` `#e4e4e4` |
| `--background-modifier-border-hover` | `--color-base-35` `#3f3f3f` | `--color-base-35` `#dadada` |
| `--background-modifier-border-focus` | `--color-base-40` `#555555` | `--color-base-40` `#bdbdbd` |
| `--background-modifier-box-shadow` | `rgba(0, 0, 0, .3)` | `rgba(0, 0, 0, .1)` |
| `--background-modifier-cover` (modal scrim) | `rgba(10, 10, 10, .4)` | `rgba(220, 220, 220, .4)` |
| `--background-modifier-message` | black at 90% | black at 90% |
| `--text-normal` | `--color-base-100` `#dadada` | `#222222` |
| `--text-muted` | `--color-base-70` `#b3b3b3` | `#5c5c5c` |
| `--text-faint` | `--color-base-50` `#666666` | `#ababab` |
| `--text-on-accent` | `#ffffff` | `#ffffff` |
| `--text-accent` | accent-1 `#a68af9` | accent `#8a5cf5` |
| `--text-accent-hover` | accent-2 `#c5b6fc` | accent-2 `#a68af9` |
| `--text-selection` | accent at **33%** | accent at **20%** |
| `--interactive-normal` | `--color-base-30` `#333333` | `--color-base-00` `#ffffff` |
| `--interactive-hover` | `--color-base-35` `#3f3f3f` | `--color-base-10` `#fafafa` |
| `--interactive-accent` | accent `#8a5cf5` | accent-1 `#9873f7` |
| `--interactive-accent-hover` | accent-1 `#a68af9` | accent-2 `#a68af9` |
| `--divider-color` | border `#333333` | border `#e4e4e4` |
| `--divider-color-hover` | accent | accent |

The hover/selection mixes are specified in **oklch** colour space (they blend
perceptual lightness), with `transparent` as the second stop; implementers
using rgb/alpha need to match the resulting appearance rather than the exact
channel math. Active-line/file state uses the same 6.7% hover mix; selected tree
rows use accent at **15%**.

## Code and inline styling tokens

| Token | Value |
|---|---|
| `--code-background` | `--background-primary-alt` (dark `#232323`, light `#fafafa`) |
| `--code-normal` | `--text-normal` |
| `--code-size` | `0.875em` |
| `--code-radius` | 8 px (block); 4 px (inline) |
| `--code-padding-x` / `-y` | 20 px / 16 px (block) |
| `--code-inline-padding-x` / `-y` | 0.3em / 0.15em |
| `--code-comment` | `--text-faint` |
| `--code-keyword` | pink |
| `--code-string` | green |
| `--code-function` | yellow |
| `--code-value` | purple |
| `--code-operator` / tag | red |
| `--code-property` | cyan |
| `--code-important` | orange |
| `--code-punctuation` | `--text-muted` |

## Typography

### Font families

- **Text / interface default**:
  `ui-sans-serif, -apple-system, BlinkMacSystemFont, system-ui, "Segoe UI",
  "Google Sans Flex", Roboto, "Inter Variable", "Inter", "Apple Color Emoji",
  "Segoe UI Emoji", "Segoe UI Symbol", sans-serif`
- **Monospace**:
  `ui-monospace, SFMono-Regular, "Cascadia Mono", "Roboto Mono",
  "DejaVu Sans Mono", "Liberation Mono", Menlo, Monaco, Consolas,
  "Source Code Pro", monospace`
- The editor text uses the same sans stack by default; user fonts override the
  front of the list.

### Sizes and line heights

| Token | Value |
|---|---|
| `--font-text-size` / `--font-preferred-size` | **16 px** |
| `--font-ui-smaller` | 12 px |
| `--font-ui-small` | 13 px |
| `--font-ui-medium` | 15 px |
| `--font-ui-large` | 20 px |
| `--font-smallest` / `-smaller` / `-small` | 0.8em / 0.875em / 0.933em |
| `--font-weight` | 400 (normal) |
| weights | 100, 200, 300, 400, 500, 600, 700, 800, 900 |
| bold modifier | +200 (so bold = 600) |
| `--line-height-normal` | **1.5** |
| `--line-height-tight` | **1.3** |
| `--p-spacing` | **1rem** (16 px); empty paragraph 0 |
| `--heading-spacing` | 2.5 × paragraph spacing = 2.5rem |

### Heading scale

Sizes are em relative to the 16 px body size; line heights and letter spacing
are in the table.

| Heading | Size | Line height | Letter spacing | Weight (static) | Weight (variable font) |
|---|---|---|---|---|---|
| H1 | 1.618em (25.9 px) | 1.2 | −0.015em | 700 | 700 |
| H2 | 1.462em (23.4 px) | 1.2 | −0.011em | 600 | 680 |
| H3 | 1.318em (21.1 px) | 1.3 | −0.008em | 600 | 660 |
| H4 | 1.188em (19.0 px) | 1.4 | −0.005em | 600 | 640 |
| H5 | 1.076em (17.2 px) | 1.5 | −0.002em | 600 | 620 |
| H6 | 1em (16 px) | 1.5 | 0 | 600 | 600 |

- Headings inherit text colour; they are never a different colour by default.
- **Inline title** uses the H1 size, line height, spacing and weight, with
  margin-bottom 0.5em.
- Table text uses body size, tight line height; table header weight = bold.

## Radius scale

| Token | Value |
|---|---|
| `--radius-s` | **4 px** |
| `--radius-m` | **8 px** |
| `--radius-l` | **12 px** |
| `--radius-xl` | **24 px** |
| Input radius | 5 px |
| Active tab | 10 px 10 px 0 0 (with 10 px concave curve) |
| Inactive tab inner | 4 px |
| Tag | 2em (pill) |
| Checkbox | 4 px |
| Scrollbar | 12 px |
| Corner shape | `round` |

## Spacing scale

| Token suffix | px |
|---|---|
| 2-1 / 2-2 / 2-3 | 2 / 4 / 6 |
| 4-1 / 4-2 / 4-3 / 4-4 / 4-5 / 4-6 | 4 / 8 / 12 / 16 / 20 / 24 |
| 4-8 / 4-9 / 4-10 / 4-12 / 4-16 / 4-18 | 32 / 36 / 40 / 48 / 64 / 72 |

## Layout dimensions

| Token | Value |
|---|---|
| Header / tab strip / view header height | 40 px |
| Ribbon width | 44 px |
| Ribbon padding | 8 px 4 px 12 px |
| Sidebar default width | 300 px (min 200 px) |
| File line width | 700 px |
| File margins (editor page) | 32 px each axis (20 px in sidebars) |
| Tab nominal / max width | 200 px / 320 px |
| Tab curve radius | 10 px |
| Divider width / hit width | 1 px / 3 px |
| Input height | 30 px |
| Scrollbar thickness | 12 px |
| Modal max width / height | 1100 px / 1000 px (narrow 800 px) |
| Prompt width / max height | 700 px / 70vh |
| Icon sizes (xs, s, m, l, xl) | 14, 16, 16, 18, 32 px |
| Icon stroke widths (xs, s, m, l, xl) | 2, 2, 2, 1.75, 1.25 px |
| Icon opacity (default / hover / active) | 0.85 / 1 / 1 |

## Elevation / shadows

Dark:

| Token | Value |
|---|---|
| `--shadow-xs` | `0 1px 6px rgba(0,0,0,.045), 0 4px 24px rgba(0,0,0,.195)` |
| `--shadow-s` | `0 1px 2px rgba(0,0,0,.121), 0 3.4px 6.7px rgba(0,0,0,.179), 0 15px 30px rgba(0,0,0,.3)` |
| `--shadow-l` | `0 1.8px 7.3px rgba(0,0,0,.071), 0 6.3px 24.7px rgba(0,0,0,.112), 0 30px 90px rgba(0,0,0,.2)` |
| Input shadow | inset highlight `rgba(255,255,255,.09)` + layered black drop shadows |
| Drag ghost | `rgba(0,0,0,.85)` background, white text |

Light:

| Token | Value |
|---|---|
| `--shadow-xs` | `0 1px 6px rgba(0,0,0,.015), 0 4px 24px rgba(0,0,0,.065)` |
| `--shadow-s` | `0 1px 2px rgba(0,0,0,.028), 0 3.4px 6.7px rgba(0,0,0,.042), 0 15px 30px rgba(0,0,0,.07)` |
| `--shadow-l` | `0 1.8px 7.3px rgba(0,0,0,.071), 0 6.3px 24.7px rgba(0,0,0,.112), 0 15px 30px rgba(0,0,0,.1)` |
| Input shadow | inset 1 px `rgba(0,0,0,.12)` + soft drop |
| Shadow edges | transparent |

## Component tokens (summary)

| Surface | Background | Text | Border / details |
|---|---|---|---|
| Title/tab strip | `--background-secondary` | `--text-muted` (focused `--text-normal`) | 1 px bottom `--divider-color` |
| Active tab | `--background-primary` | `--text-normal` (focused) | 1 px outline `--divider-color`, 10 px top radius |
| Inactive tab | transparent | `--text-faint` | hover 6.7% tint; 4 px inner radius |
| View header | `--background-primary` | `--text-muted` (focused active `--text-normal`) | 1 px transparent bottom |
| Sidebar / ribbon | `--background-secondary` | `--text-muted` | 1 px right/left divider |
| Vault profile footer | `--background-secondary` | `--text-normal` | 1 px top divider |
| Status bar | `--background-secondary` | `--text-muted` | 1 px top/left divider, 8 px top-left radius |
| Menu / modal / prompt | `--background-primary` (menu: `--background-secondary`) | `--text-normal` | 1 px `--background-modifier-border-hover`, radius 8 (menu) / 12 (modal) |
| Tree row | transparent | `--text-muted` | hover 6.7%; active file 6.7%; selected 15% accent; radius 8 |
| Tag pill | 10% accent | `--text-accent` | 2em radius, 0.65em / 0.25em padding |
| Checkbox checked | `--interactive-accent` | marker `--background-primary` | 4 px radius, size 16 px |
| Blockquote | transparent | inherit | 2 px left `--interactive-accent` |
| Embed | inherit | inherit | 2 px left `--interactive-accent`, 24 px left padding |
| Horizontal rule | — | — | 2 px `--background-modifier-border` |

- Scrollbars: 12 px thick, 12 px radius, transparent track, thumb 10% of the
  foreground colour, active/hover thumb 20%.
- Focus rings: 2 px `--background-modifier-border-focus` for roving focus, 3 px
  for keyboard/focus-visible on icon buttons, 2 px `--interactive-accent` while
  inline-editing.
- Linked/unresolved links use `--text-accent`; unresolved links are drawn at
  70% opacity with a dotted/solid faint underline.
