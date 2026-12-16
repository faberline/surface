# 0003: Drawing a terminal character grid

Status: Accepted. The owner chose option C on 2026-12-11. It is built; see
"What was built".
Date: 2026-12-11, updated 2026-12-14

A terminal emulator needs a grid of fixed-width cells. 80x24 is the small
case; a large window is about 250x70 (17,500 cells). Each cell has its own
foreground, background and weight. There is a cursor. The grid changes many
times per second. This note lists the ways to draw it, the choice, and what
was built.
Line numbers are from `origin/main` at `be588c63`.

## What exists

- A view is a `Node` with one `Style`. A text node has one string, one
  `TextStyle` and one color (`PaintOp::StyledText`,
  `crates/surface/src/paint.rs:76`). No API puts two colors in one run.
- Layout caches per node. Taffy measures a text node again only when its
  text or style changes (`docs/perf-long-text.md`).
- The renderer does not cache text. Each frame it builds a glyphon `Buffer`
  and shapes every visible text op again
  (`Renderer::prepare_text_run`, `crates/surface-wgpu/src/lib.rs:916`).
  Each text op also takes its own `TextRenderer`, vertex buffer, scissor
  and draw call.
- `docs/perf-long-text.md` measured about 3 to 4 ms of render CPU for 5,000
  visible characters in 20 nodes, on a loaded M1 Max.
- The only custom paint hook is `View::paint_fill_contour`. It returns one
  filled vector contour. It cannot draw text.
- `Node::raster_image` draws app-supplied RGBA8 pixels. The raster cache
  keys on the pixel allocation, so new pixels mean a new texture upload.
- On macOS, `HostConfig::with_native_layer` puts one app-owned `CALayer`
  under one layout node. The host config holds one slot.
- The vendored cosmic-text 0.12.1 supports a color per span
  (`Attrs::color_opt`), which glyphon honors per glyph
  (`third-party/glyphon/src/text_render.rs:245`). It also has
  `Buffer::set_monospace_width`, which snaps every advance to a multiple of
  one cell width, including fallback faces such as CJK.

## Options

### A. One node per cell, no framework change

Works today. 80x24 is 1,920 Taffy nodes, 1,920 shapings, and 1,920 glyphon
renderers and draw calls on every frame. 250x70 is 17,500 of each. One node
per row cuts the count but loses the per-cell colors.
Cost in Surface: none. Not usable beyond a demo.

### B. Styled text spans on a text node

Add spans to a text node: byte range, color, weight, and optionally a
background. The renderer passes them to `Buffer::set_rich_text`.

- Good: it is useful outside terminals (syntax colors, rich labels). The
  renderer change is small.
- A cell grid still does not follow. Glyph advances come from shaping, so
  the node also needs a monospace-width switch. Backgrounds and the cursor
  are not text; they need quads that the node computes from cluster bounds.
- Cost per update stays high. With one node per row, a changed row is
  measured by layout and every visible row is shaped again by the renderer,
  each with its own draw call. With one node for the screen, layout measures
  the whole screen on every change (the "one node" shape in
  `docs/perf-long-text.md`: about 11 ms at 5,000 characters).
- It touches the public text model: DOM export, accessibility text ranges
  and the editing code all assume one style per node.

Cost in Surface: medium, and spread over `surface`, `surface-app` and
`surface-wgpu`. It does not reach the update rate a terminal needs without
also adding a shaping cache.

### C. A dedicated cell-grid node (chosen)

A new node kind that carries plain grid data and paints cells directly.

- `surface` (no platform types): a `CellGrid` value with columns, rows,
  a shared `Arc<[Cell]>` (character, foreground, background, flags for bold,
  italic, underline, inverse, wide), a cursor (position and shape), a font
  family and a font size. `Node::cell_grid(grid)` attaches it.
- Layout: the size is `columns x cell width` by `rows x line height`. The
  cell width is one advance of the family, asked once from the
  `TextMeasurer` through a new method with a default body. Content changes
  never run a measure. A resize reports the columns and rows that fit, so
  the app can resize its PTY.
- Paint: one new `ExtendedPaintOp::CellGrid` holding the rect, the clip and
  the same `Arc`. Compile does not walk cells.
- Renderer (`surface-wgpu`): backgrounds and the cursor are quads, merged
  per run of equal color, through the existing quad pipeline. Glyphs use one
  glyphon `Buffer` per row with per-span colors and
  `set_monospace_width(cell width)`, so every glyph sits on the grid. The
  renderer keeps the row buffers between frames and shapes only rows whose
  cells changed. All rows go to one `TextRenderer::prepare` call: one vertex
  buffer and one draw call for the grid.
- Accessibility and DOM export see one text node whose value is the rows as
  plain text. Selection and copy stay in the application at first.

Inverse swaps the two colors of a cell as given. A transparent background
then gives an invisible glyph, so the application must pass an opaque
background with inverse.

Cost in Surface: the largest single change (a new op, a renderer module
with a row cache, runtime plumbing, export). It is additive: no existing API
or paint op changes, and goldens of other content stay byte-identical. It
needs a registered monospace font, which `HostConfig::with_font` now gives.
Expected frame cost: proportional to the changed rows, not to the screen.
This must be measured on a real adapter before it is claimed.

### D. The application draws its own pixels

Two forms exist today and need no Surface change.

- `Node::raster_image`: the app rasterizes the grid on the CPU and hands
  over RGBA8 pixels. A 250x70 grid at scale 2 is about 4000x2400, 38 MB per
  upload, on every change. The app needs its own font stack and must know
  the scale factor. Too slow at terminal update rates.
- `HostConfig::with_native_layer` (macOS): the app renders into its own
  `CAMetalLayer` under a layout node. It is fast and fully in the app's
  control. But the app writes and owns a complete GPU text renderer, the
  host has one slot (hangar shows several terminals), and headless
  screenshots and DevTools do not see it.

Cost in Surface: none, or a small change for more than one slot. The cost
moves to every terminal-like application.

## Decision

Option C. It is the only option whose update cost follows the changed rows,
and it keeps layout, paint and screenshots inside Surface. Option B (spans)
stays worth doing later for rich text in ordinary nodes. It is not a
prerequisite.

## What was built

The API is in `docs/architecture.md`, "Character grid". It differs from the
sketch above in these points:

- The node takes its size from its style, like a raster node. The grid adds
  no layout size. The runtime reports the columns and rows that fit through
  `Application::cell_grid_fit_changed`, one frame before the application's
  rebuilt grid is drawn.
- The cell width is the exact advance of "0" (`TextMeasurer::cell_metrics`),
  not a rounded text measure.
- The renderer does not use `Buffer::set_monospace_width`. That call only
  rescales glyphs of monospace fallback faces. Instead, a row is one glyphon
  buffer when every glyph already sits on its column (0.25 pixel tolerance).
  Otherwise the row is split, and each part starts on its own column: an
  ASCII run of the grid face, or one character from a fallback face. A
  proportional grid face gives one part per character.
- Shaped rows are kept by content (characters, drawn foreground, weight,
  style and cell width), not by row index. A scrolled row is reused.
  Backgrounds, the cursor and underlines are not part of the key.
- A grid costs three draw calls: background and shape quads, one glyph
  batch, then underline, strikethrough and cursor quads. Quad edges are
  rounded to physical pixels and filled with no soft border, so neighbors
  have no seams at a fractional scale.
- Added 2026-12-13: the box-drawing and block characters (U+2500 to U+259F)
  are not shaped. With a font, their glyphs left gaps in rows higher than the
  font's own height and seams between full blocks. The renderer draws them as
  quads from the cell edges (`crates/surface-wgpu/src/cell_shapes.rs`); the
  rules are in `docs/architecture.md`. They are built again on every frame
  and are not part of the row cache, so a frame full of them shapes nothing.
- Added 2026-12-13: `CellFlags::STRIKETHROUGH`. Its height is half the
  x-height of the grid's face above the baseline.
- Added 2026-12-14: `CellFlags::ITALIC` and `CellGrid::ligatures(bool)`
  (enabled by default). Disabling ligatures (`grid.ligatures(false)`) passes
  `Attrs::with_ligatures(false)` to vendored `cosmic-text`, which disables
  `liga`, `clig`, `dlig`, `hlig`, and `calt` (contextual alternates used by
  coding fonts such as JetBrains Mono and Fira Code) in `ShapePlanCache`. Both
  `italic` and `ligatures` are part of the row cache key.
- Added 2026-12-14: `surface::Cell` stores optional trailing zero-width
  codepoints in `extra: Option<Arc<str>>` via `Cell::with_extra`,
  `Cell::with_zerowidth(&[char])`, and `Cell::extra()`. Normal single-scalar
  cells stay `None` with zero heap allocation, while multi-codepoint clusters
  preserve variation selectors (`VS16` `\u{FE0F}`), combining marks, ZWJ
  (`\u{200D}`) emoji chains (such as `👨‍💻`), and skin-tone modifiers. In
  `crates/surface-wgpu/src/cell_grid.rs`, fallback splitting keeps Regional
  Indicator flag pairs (`\u{1F1E6}..=\u{1F1FF}`, such as `🇹🇼`), ZWJ chains,
  and trailing skin-tone modifiers together in one shaped segment anchored at
  the starting column.
- Added 2026-12-14: `TextSystem::add_font_file(path)` and
  `HostConfig::with_font_file(path)` (non-`wasm32`) load application or system
  fallback font files/collections via `fontdb`'s zero-copy memory-mapped loader
  (`load_font_file`), avoiding copying large files such as the 183 MB
  `/System/Library/Fonts/Apple Color Emoji.ttc` into heap memory (verified
  under 250 ms across six macOS system fallback fonts in
  `apple_color_emoji_mmap_rasterizes_color_bitmaps_for_single_vs16_and_zwj`).
  Missing or unreadable paths passed to `HostConfig::with_font_file` are
  ignored gracefully.
- Added 2026-12-14: vendored `cosmic-text` macOS fallback ordering
  (`third-party/cosmic-text/src/font/fallback/macos.rs`) places `.SF NS`,
  `Menlo`, `Apple Symbols`, `STIX Two Math`, `Zapf Dingbats`, and
  `Apple Braille` ahead of `Apple Color Emoji`, so plain TUI and math symbols
  resolve to monochrome symbol/math faces first. Meanwhile, `shape_fallback`
  (`third-party/cosmic-text/src/shape.rs`) checks whether a cluster contains
  `VS16` (`\u{FE0F}`) when shaped by a non-color face (lacking `sbix`, `cbdt`,
  `colr`, or `svg` tables) and marks it missing so fallback continues to a
  loaded color emoji font such as `Apple Color Emoji` (falling back to the
  monochrome glyphs if no color font is loaded).
- glyphon still builds the glyph vertices of every visible row on each
  frame, because its atlas is trimmed per frame. Only shaping is cached.

Not in the first version (remaining limits):

- Cursor blink. The application toggles the cursor.
- Selection, copy and scrollback. They stay in the application.
- Cells in DOM snapshots, DevTools and the accessibility tree. The
  accessibility tree sees the node's label only. Added 2026-12-13: the
  devtools methods `DOM.snapshot` and `DOM.query` report the size, text and
  cursor of a grid, without per-cell data (see
  [devtools-protocol.md](../devtools-protocol.md)). Other DOM snapshots omit
  the grid.
- A change of `Application::text_scale` does not resize the grid font.

## Measurements

One run on 2026-12-12: Apple M1 Max, Metal, release build, scale 2,
offscreen target, 13 pixel Tuffy, a color or weight change about every ten
cells. `gpu_offscreen_cell_grid_timing` prints these numbers. Each is the
median of 30 frames of `Renderer::render_extended`, without the wait for the
GPU. The machine was not idle. Treat them as an order of size.

| Frame | 80x24 | 250x70 |
|---|---|---|
| Unchanged screen | 0.28 ms | 3.3 ms |
| Cursor moved | 0.34 ms | 2.9 ms |
| Scrolled by one row (about 1 row shaped) | 0.55 ms | 3.6 ms |
| New content (14 of 24 and 30 of 70 rows shaped) | 3.2 ms | 24 ms |

- The cost of a frame follows the rows that changed. Shaping one 250-cell
  row with many spans costs about 0.7 ms.
- A frame that replaces every row of a 250x70 screen is over one 60 Hz
  frame. A terminal should coalesce output and draw at most once per frame.
- The unchanged 250x70 frame is the per-frame glyph vertex work in glyphon.
  Keeping prepared vertices for unchanged rows is the next step if it
  matters.
- Not measured: a real window with presentation, a real monospace or CJK
  font, and the application's cost to build the `CellGrid`.

## Checks

- `crates/surface/src/cell_grid.rs`: the data model, the fit and the paint
  compile.
- `crates/surface-wgpu/src/cell_grid.rs`: columns, splitting, the row cache
  and the quads, without a GPU.
- `crates/surface-wgpu/src/cell_shapes.rs`: every character of the range,
  the joins at cell edges and the line widths, without a GPU.
- `crates/surface-app/tests/cell_grid_fit.rs`: the fit report and the
  rebuild.
- `crates/surface-wgpu/tests/it/cell_grid.rs`: four ignored GPU tests. One
  reads pixels for cell colors, glyphs, the cursor, the clip, a 1.5 scale
  and row reuse. One reads pixels for unbroken lines, full blocks without
  seams and strikethrough at scales 1 to 2. One draws the box and block
  characters into a picture. The last prints the timings above.
