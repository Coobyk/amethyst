# 16 — Attachments and embeds

Behavioural specification for images, audio, video, and PDF attachments inside notes and Canvas, based on Obsidian 1.16.2. Attachments are ordinary files in the vault; embeds render them inline and links open their viewer.

## 1. Supported attachments

| Kind | Extensions | Inline preview | Full viewer |
|---|---|---|---|
| Images | `avif`, `bmp`, `gif`, `jpeg`, `jpg`, `png`, `svg`, `webp` | Yes, at natural or explicit size | Image viewer / lightbox |
| Audio | `3gp`, `flac`, `m4a`, `mp3`, `oga`, `ogg`, `opus`, `wav` | Yes, audio controls | Audio player tab |
| Video | `mkv`, `mov`, `mp4`, `ogv`, `webm` | Yes, video controls; falls back to audio when appropriate | Video player tab |
| PDF | `pdf` | Yes, embedded PDF viewer | PDF viewer tab |

- Extension checks are case-insensitive.
- Capability depends on the platform’s codecs for audio/video. Unsupported codecs must fail visibly in the player rather than crash the document.
- Other file types are not embedded as media; they show a generic attachment chip/link that opens them.

## 2. Reference syntax

### Link versus embed

- **Link**: `[[file.png]]`, `[[file.pdf]]`, or `[label](path/file.png)` inserts a clickable link. Clicking it opens the attachment viewer.
- **Embed**: prefix the reference with `!`: `![[file.png]]`, `![[clip.mp3]]`, `![[movie.mp4]]`, `![[document.pdf]]`. Markdown image syntax `![alt](path/image.png)` is also an embed.
- External images use `![alt](https://…)`; an external embed is not a vault transfer and remains network-loaded.
- Internal links and embeds may target a path relative to the current note or a vault-root path. Markdown destinations must URL-encode spaces and special characters.
- Non-Markdown attachments must include their file extension in wikilinks and embeds; `.md` is the only extension that can normally be omitted.
- A missing target renders an inline warning/empty-embed state with the stored path or link text, not a broken image icon alone.

### Image sizing and alt text

- Image embeds accept a trailing size suffix after the last `|`:
  - `![[image.png|100]]` — width 100 px; height scales proportionally.
  - `![[image.png|100x145]]` — width 100 px and height 145 px.
  - Spaces around the `x` are tolerated: `100 x 145`.
  - `![alt|250](https://example.com/a.png)` — width 250 px, with the remaining text as alt text.
  - A non-numeric final segment is treated as alt text rather than a size.
- In the Markdown form, the size suffix also works at the end of the title/alt field: `![alt|250x150](image.png)`.
- A width-only embed preserves the image’s intrinsic aspect ratio. When a width and height are both given, both are applied as HTML width/height attributes.
- Internal embeds may carry additional fragment options before the size, such as `![[Drawing.png#invert|300]]`.
- `#invert` inverts the image in dark mode, useful for black-on-transparent diagrams.
- Alt text is used for accessibility and is shown as the lightbox title when present.

### Attachment fragments

- **Images**: `#invert` toggles dark-mode inversion. The size suffix remains separate after `|`.
- **PDFs**:
  - `#page=N` opens page N.
  - `#height=N` sets the embedded viewer height in pixels.
  - Combine with `&`: `![[Document.pdf#page=3&height=400]]`.
  - Obsidian-generated links may also include `#offset=…`, `#annotation=…`, or `#selection=…` fragments; preserve them and pass them to the viewer when understood.
- **Notes**: `#Heading` or `#^block-id` narrows an embedded note to that section or block.
- **Canvas**: an embedded `.canvas` shows a read-only minimap of card shapes and edge lines. Text inside canvas cards is not rendered in the embed.
- **Video/audio**: fragments are not required beyond normal media loading.

### Embedding by drag and drop

- On desktop, dropping a supported attachment from the OS or file explorer into an open note inserts an embed at the drop point (normally `![[name.ext]]`).
- Files copied into the vault are saved under the configured attachment location:
  - vault root,
  - a subfolder under the current note’s folder,
  - or a specified folder path.
- Generated attachment names are unique. Duplicate names receive a numeric suffix before the extension rather than overwriting.
- Markdown mode inserts a Markdown image/link instead of a wikilink when “Use `[[Wikilinks]]`” is off.

## 3. Image rendering

- In Reading and Live Preview, an image embed is rendered inline at the insertion point. It is not forced into a full-width figure.
- With no explicit size, the image displays at its natural size clipped to the content column’s maximum width. With a width-only size, the height follows the intrinsic aspect ratio.
- Image surfaces use the theme’s image radius/corner treatment. They do not have a decorative frame.
- **GIF**: animated as delivered; no manual frame controls are required.
- **SVG**: rendered inline as an image; external scripts are not executed. Missing resources show the alt text.
- **Canvas**: an image file card contains the image inside the card bounds, maximising it while preserving aspect ratio. The card adjusts to the image aspect ratio on first load unless the user has already set a deliberate ratio.
- **Lightbox**: clicking an image embed opens a modal lightbox over the note. The lightbox supports:
  - Escape or Space to close,
  - wheel/pinch zoom around the pointer,
  - double-click to zoom in/out,
  - drag to pan while zoomed,
  - left/right navigation when multiple images are in the current gallery,
  - title text from alt/title or the file name.
- A broken image shows a visible error/alt-text fallback, not an empty box.

## 4. Audio rendering

- Audio embeds render as an inline audio player with native-style controls: play/pause, seek bar, elapsed and total time, and volume. Download is disabled where the platform control supports it.
- Autoplay is off. The player does not monopolise page scrolling or keyboard shortcuts.
- In a note, the player is constrained to the content width and sits in the normal text flow. In a Canvas file card, the card height collapses to the player’s natural height (about 42 px) while width remains editable.
- A video container that reports no video stream/dimensions falls back to the audio player for the same source.
- If the file is missing or the codec is unsupported, show a clear player error; do not produce a silent blank rectangle.

## 5. Video rendering

- Video embeds render an inline HTML video element with controls and metadata preloading. Playback starts only after the user presses play.
- The initial frame is displayed as the poster/placeholder once metadata loads. The player respects the content column width; explicit width/height attributes scale it without distortion.
- In a Canvas file card, the video fills the card and the card adjusts to the video’s aspect ratio on first load.
- If the video file has no video dimensions (audio-only container), present it with the audio controls described above.
- Missing files and unsupported codecs show an error state. The UI must not automatically download or transcode remote media.
- Clicking a video’s title/link opens the video in its own viewer tab; the embed remains usable in the note.

## 6. PDF rendering

- A PDF embed renders an inline PDF.js-style viewer in a bordered container spanning the content width. Default height is 800 px; width is 100%.
- The viewer renders pages sequentially, supports scrolling, lazy page rendering, selectable text, links, and search.
- Toolbar controls include:
  - page number entry and total page count,
  - previous/next page,
  - zoom in/out,
  - fit width and fit height,
  - sidebar with thumbnails and document outline,
  - search,
  - display options such as spread mode and theme adaptation,
  - a menu for document actions.
- `#page=N` scrolls to page N when the embed opens. `#height=N` sets the container height in CSS pixels (clamped to a sensible minimum) and overrides the default 800 px. The two options combine with `&`.
- In a Canvas file card, the PDF fills the card. Canvas adds a “Save current position” action that writes the current page back into the card’s `subpath` as `#page=N`.
- Password-protected PDFs show a password prompt; invalid passwords show an inline error and allow retrying. A failed/corrupt PDF shows a clear error message instead of an empty viewer.
- The viewer should adapt to light/dark theme when that option is enabled, without altering the PDF file.

## 7. Note, canvas, and generic embeds

- `![[Note]]` renders an embedded, independently scrollable note excerpt. `![[Note#Heading]]` and `![[Note#^block-id]]` embed only that section or block. Embedded notes should stay up to date when the source changes and expose a link to open the source.
- `![[File.canvas]]` renders a read-only mini-map of cards (as placed rectangles and curved edges). Text content is intentionally omitted in the embed; opening the canvas shows the full view.
- An embed of an unsupported file renders a compact file chip with the file name and icon. Clicking it opens the file with its usual handler.
- Embedded notes carry an “open” indicator/link when not in a focused canvas card. In Canvas, the card itself is the navigation surface.

## 8. Attachment linking, updating, and deletion

- Attachments participate in the same link index as notes. Renaming or moving an attachment updates wikilinks, Markdown links, image embeds, and canvas file cards that target it.
- Changing an image’s width in a note does not modify the image file; the dimensions live in the link syntax.
- Deleting an attachment leaves referring links and embeds in place but marks them missing. Deleting a note does not delete its attachments unless the vault’s attachment-cleanup option is enabled.
- Links to attachments from outside the vault use standard relative or URL-encoded paths and must not be rewritten as internal vault links.

## 9. Acceptance checklist

- `![[image.png|100]]` renders at 100 px wide with preserved aspect ratio; `|100x145` sets both dimensions.
- `![alt|250](url)` renders at 250 px and preserves alt text/title in accessibility and lightbox.
- Audio and video embeds use native controllable players, do not autoplay, and fall back from silent video to audio when no video track is present.
- `![[document.pdf]]` shows an inline viewer at 800 px height; `#page=3&height=400` opens page 3 at 400 px height.
- Missing or invalid media shows an explicit error state; no silent blank embeds.
- Clicking an image opens a closable lightbox with zoom/pan; Escape closes it.
- Canvas image/video cards preserve media aspect ratio, audio cards collapse to player height, and PDF cards can save the current page into the link subpath.
- Renaming an attachment updates all referencing links and canvas cards while preserving display text.
