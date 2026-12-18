# Architecture

## From state to a frame

`UI = f(state)` describes the declarative view. A frame also depends on
focus, scrolling, editing, viewport, fonts and time. The app can receive
several messages before one rebuild. A resize or wake can request a rebuild
with no messages. Keep the app's view safe to run again.

The native window and WebGPU canvas follow the same path. Arrows show
data flow. The host supplies the viewport and clock, then presents the frame.

```mermaid
flowchart LR
    E[Input or wake] --> Q[Queue and Application]
    Q --> V[View]
    V --> B[Candidate DOM and bindings]
    B -->|validated| R[Runtime]
    R --> L[Layout and interaction]
    L --> D[ExtendedDisplayList]
    D --> G[surface-wgpu]
    G --> N[Native window]
    G --> W[WebGPU canvas]
    L -. geometry changed .-> Q
```

Module ownership in [surface-app](../crates/surface-app/src):

- `application.rs` defines host events and callbacks. `queue.rs` keeps
  messages, close requests, scrolling and focus requests in named channels.
- `view.rs` and its child modules describe nodes, gestures, text input,
  keyboard navigation and modal layers. `view/binding.rs` prepares a fresh
  MicroDom and bindings. A rejected candidate leaves the installed tree alive.
- `View::lifetime` returns a non-owning observer. The marker passes to the
  installed binding. Hosts can release old reactive scopes after the last
  binding goes away without taking over a paint callback.
- `runtime.rs` drains messages and installs prepared views.
  `runtime/dispatch.rs` handles input. `runtime/render.rs` settles geometry
  and builds the display list. A geometry hook can request another frame.
  The runtime reports host preferences through the application contract.
  It advances touch momentum before layout and applies overscroll to the
  paint group using the current frame's bounds.

The optional `ui-runtime` owns component hooks. `surface-element` converts
its snapshots to views. Applications can also implement `Application`
directly. HTML consumers use `surface-material-html` and the shared tokens.
The browser lays out the resulting native HTML controls.

For command menus with a separate trigger, keep the original `MenuAnchor`
through rendering. `Theme::command_menu_layout` and
`Theme::command_menu_overlay_with_typeahead_state` share the same
density-aware measurement and placement. A pointer context menu still
uses a point. Converting a trigger rectangle to a point changes the room
available for horizontal placement.

## Out-of-band updates and wake

Input is not the only source of change. Timers, workers and async results
also change state. Two paths cover them.

- **Same thread.** `Runtime::apply(message)` runs `update` and rebuilds.
  `Runtime::queue().post(message)` queues a message. A post made inside
  `update` runs after that `update` returns, in order. It never re-enters
  `update`. Equal messages do not coalesce; each post runs once.
- **Any thread.** `surface_platform::run_with_wake(options, |wake| ...)`
  hands the app a `WakeHandle`. It is `Clone + Send + Sync` and works on
  native and on the web, so
  `let f: Arc<dyn Fn() + Send + Sync> = Arc::new(move || wake.wake());`
  fits a worker callback. The handle carries no message. A wake calls
  `Application::wake(&mut self)` on the event loop thread; poll your worker
  there and drain everything that is ready. Many calls coalesce into one
  pending event, one `wake` call and one redraw. A call made while `wake`
  runs schedules one more, so the last call is never lost.
- **Headless run.** `run_headless_runtime` has no `WakeHandle` and no event
  loop. It calls `Runtime::wake` once before the frame of each devtools
  request, so a snapshot or screenshot shows what other threads produced
  before the request. Nothing runs between requests: a worker must not wait
  for a wake to go on, and `Application::wake` must accept a call with no
  new work. The limit for a hidden window does not apply.

## Window close

On native desktop a close request no longer exits the loop at once. The host
calls `Runtime::request_close`, which calls `Application::close_requested`
once. It returns `CloseDecision::Allow` (the default, so old apps behave as
before) or `CloseDecision::Cancel`. After a cancel the window and the app
state stay, and later events run. The app can close later, for example after
a "discard and close" choice, with `Queue::close()` from `update` or `wake`.
That command skips the hook, and from inside `close_requested` it takes
effect at once. The host checks it in `about_to_wait`, so every path that
runs `update` (input, wake, bridge, cut) is covered, and then ends the event
loop. A close request that arrives after the loop began to exit is ignored. The loop returns normally from
`run_with_wake`, so the app state is dropped by `Drop` and
`std::process::exit` is not used. The host drops the GPU and the window
first, then the app state, so cleanup in `Drop` does not run behind a frozen
window. A caller of `run_runtime` that keeps its own `Rc<RefCell<Runtime>>`
clone delays the app drop until that clone is gone. The web host has no window close and does not use this path.

On macOS, `surface-platform` always rewires the default App menu Quit item
(`Cmd+Q` and App menu Quit) so those exits route through
`Application::close_requested` (honoring `CloseDecision::Cancel`), then exit
the event loop normally and run `Application::drop`. Paths that reach AppKit
`NSApplication terminate:` directly without going through the menu item (system
logout, shutdown, Dock Quit), as well as `SIGTERM`, `SIGHUP`, `SIGKILL`, and
crashes, still bypass `close_requested` and `Drop` because winit 0.30.13's app
delegate does not expose `applicationShouldTerminate:` or an
`applicationWillTerminate:` hook.

## App key handler

`View::on_key(|press| ...)` lets an app see a key press in the focused
node, for example a chat field (#103). A `KeyPress` holds a Surface `Key`
and `Modifiers` (`shift`, `control`, `alt` for Option, `meta` for Command).
The hosts map winit and DOM keys to these types inside `surface-platform`
(`key_route.rs`); no platform type leaves it. `Key` is `non_exhaustive`.

- **Function keys and Insert.** `Key::F1` to `Key::F12` and `Key::Insert`
  reach the handler on both hosts. The system can keep a function key, for
  example as a media key on macOS. On the web the handler runs during the
  DOM keydown, so a function key that it takes does not also reach the
  browser, and one that it leaves keeps the browser action. Devtools
  semantic keys have no function keys; a test calls `Runtime::key`.
- **Option as Meta (native macOS only).** By default Option types special
  characters, so Option+b reaches the handler as `"∫"` with `alt`.
  `HostConfig::with_option_as_meta` treats both Option keys as Meta, and
  `HostConfig::with_left_option_as_meta` treats only the left Option key as
  Meta while keeping the right Option key on the macOS layout for accented and
  special characters. When active for the pressed Option key, Option+b gives
  `Character("b")` with `alt` and types no character into a field.
- **Control chords under a non-Latin input source (native macOS).** The
  Zhuyin layout gives `"ㄏ"` for the C key, also with Control. The handler
  gets the printable ASCII character of the last used ASCII-capable layout:
  `"c"`, or `"["` for Control+[. Chords with Option as Meta do the same.
  Latin layouts keep their own characters. Control+Alt is AltGr on some
  platforms and is not translated. Other platforms and the web do not
  translate.

- **Order.** The handler runs first, before the field's own key handling
  (newline, Activate, Escape, caret moves, Tab, shortcuts). It returns
  `Some(message)` to consume the press: the field does not see it and
  `message` runs. `None` passes the press to the field unchanged.
- **Menu case.** A slash menu that is open while the field keeps focus is
  app state. The field's handler reads it and consumes ArrowUp, ArrowDown,
  Enter and Escape; the field value, the caret and a `modal` panel do not see
  them. When the menu is closed, the handler passes these keys.
- **Composition.** The handler is not called during an IME composition.
  The composition owns the key, and Enter commits the candidate; it never
  becomes "send". The runtime checks its own editor state, and the host
  adds its platform state: the native IME snapshot, the DOM composition
  flags, and `keyCode` 229, which Safari sends for the Enter that commits
  after `compositionend`.
- **Defaults.** `KeyPress::text_action()` maps Enter with no modifier to
  `TextAction::Submit` and Shift+Enter to `TextAction::NewLine`. Apps may
  use it or read the raw key.
- **No handler.** The host path is the same as before. Enter inserts a
  newline in a multiline field and activates elsewhere.

## Key order without a window

`Runtime::key_stroke(&stroke, ascii)` in `surface-app` holds the order of
the native host, so a test without a window gets the same result:

1. A composition in the focused field owns the key.
2. `Runtime::key`, the handler of the focused node.
3. `Runtime::shortcut`, the app shortcuts (not on `wasm32`).
4. The default action of the field or the focused control.

A `KeyStroke` holds the logical `Key`, the text that the press types, the
modifiers, the repeat flag and Option-as-Meta. Build it with
`KeyStroke::new` or from a `KeyPress`. Set the text with `with_text`; a
press without it types nothing. `ascii` returns the key of the same physical
press on an ASCII-capable layout, and is called only when a chord needs it.

Steps 1 to 3 run inside the call. The `KeyOutcome` says what is left:

```rust
match runtime.key_stroke(&stroke, || None)? {
    KeyOutcome::Dispatch(event) => { runtime.dispatch(event)?; }
    KeyOutcome::Copy | KeyOutcome::Cut => { /* selected_text, cut_selection */ }
    KeyOutcome::Paste => { /* dispatch Event::Text */ }
    KeyOutcome::Composing | KeyOutcome::Consumed | KeyOutcome::Unused => {}
}
```

Call `Runtime::key_released` when a key goes up. Hosts that need to report
an activation error can call `Runtime::try_release_key` instead. Space
activates on release only if the control still has focus in the same scope.

The hosts map their platform keys in `surface-platform`, `key_route.rs`.
The winit path (`native_key`) calls `key_stroke`; `key_input` applies the
outcome and owns the clipboard. The web textarea and embedded paths run the
composition check and `Runtime::key`, then the browser's own field handling
(`web_key`).
Real-device IME evidence (macOS Zhuyin and Cangjie) is tracked in #48.

`NodeId` is an arena index for the current tree. It is not durable identity.
Use a stable ID for an interactive node. Duplicate IDs return `DomError`.
Focus and pending pointer presses store stable IDs. Disabling a container
also disables its descendants. Text input is controlled by application
state. It must return the current value on each view call.

## MicroDOM and geometry

`MicroDom` stores node records in one `Vec`. Parent, first-child,
last-child, and next-sibling links are typed indices. Stable IDs and
role/name selectors have deterministic indexes. Snapshots contain semantic
data and styles, with no closures or platform handles. Schema version 1 is
separate from the pre-existing `SurfaceSnapshot` schema. `MicroDom::from_snapshot` rebuilds a tree from a snapshot and returns `DomError` for a bad version, a duplicate ID or broken links.

`Runtime::snapshot()` adds current interaction and editor state, with
matching layout when available. `Runtime::export_dom()` serializes it as
versioned JSON. See [DOM export](dom-export.md).

`LayoutEngine` retains a Taffy tree. With unchanged topology it updates only
changed layout inputs and text contexts. Taffy caches the measurements.
A topology change rebuilds that layout tree. This is not a keyed Virtual
DOM diff. Text measurement and paint use the same font system and width.
Coordinates use logical pixels. Only the host converts them to device
pixels.

`ComputedDom` holds absolute bounds and ancestor clips. Scroll offsets
shift descendants. Stable sibling sorting by `z_index` defines paint order.
Fixed layers use viewport coordinates and escape ancestor clips and scroll.
They paint after flow content, ordered by `z_index`.
Hit testing walks that order backwards and checks bounds, clipping, and
enabled control roles. This supports the current layout model; it is not
the full CSS stacking-context model. `ComputedDom::changed_since` lists the nodes whose bounds or clip differ from an earlier frame.

The display list contains ordered rounded quads, borders and text. It has no wgpu
types. The backend preserves order when mixing text and rectangles.
There is no incremental GPU damage optimization yet; each dirty frame
paints a full display list. `DisplayList::damage` returns the visible rectangles of the ops that differ from an earlier list.

## Platform boundary

`surface-platform` owns winit windows, a browser canvas, GPU initialization,
resize, scale changes, and device surface recovery. It translates native
and web events into the same `surface_app::Event` values.

`surface-wgpu` owns the device, queue, shaders, font database, glyph atlas,
and text renderers. It supports native and WebGPU adapters through wgpu.
Its default font database contains bundled Tuffy and Noto Sans CJK TC. The
browser build bundles a Big5-common subset of the CJK font; see
`docs/web-font.md`. Call `TextSystem::add_font` before the first render for
other script coverage.

An application registers its own fonts on the host. Pass the bytes of each
font file to `HostConfig::with_font` and start the app with
`run_with_host_config`. The native and the web host add the fonts to the
renderer's text system before the first frame. The headless host takes the
same bytes through `run_headless_runtime_with_fonts`. Text selects a
registered font with `Style::font_family(FontFamily::Named(..))` and the
family name that the font file declares. Layout and painting read the same
text system, so they use the same face.

`mount` takes the same config. Each app has its own fonts: a second app on
the page, or an app mounted again after an unmount, needs its own
`with_font` calls.

```rust
let config = HostConfig::new(Options::default())
    .with_font(include_bytes!("../assets/MyMono-Regular.ttf").to_vec())
    .with_font(include_bytes!("../assets/MyMono-Bold.ttf").to_vec());
surface_platform::run_with_host_config(config, |_, _| build_runtime())
```

Surface loads no system fonts and bundles no monospace face. A family name
that no registered face carries shapes like the default family.
The editor and renderer share shaped caret and selection geometry.
See [text input](text-input.md) for the tested input paths and remaining gates.

### Character grid

A terminal draws its screen with one node, not one node per cell.
`Node::cell_grid(CellGrid)` attaches a grid of fixed-width cells. Each
`Cell` has a character, a foreground, a background and flags (bold,
underline, strikethrough, inverse, wide). The grid also has a font family, a font size, a
row height and an optional `CellCursor`.

```rust
let cells: Vec<Cell> = screen.cells().map(to_cell).collect();
let grid = CellGrid::new(columns, rows, cells)
    .unwrap()
    .font_family(FontFamily::Named("MyMono".into()))
    .font_size(13.)
    .cursor(Some(cursor));
View::new(
    Node::new(Role::Group, "Terminal")
        .id("terminal")
        .cell_grid(grid)
        .styled(Style::column().width(Length::Percent(1.)).height(Length::Percent(1.))),
)
```

- The node takes its size from its style. Content never runs a layout
  measure. Cells outside the node are cut off.
- The cell width is the advance of "0" in the grid's face
  (`TextMeasurer::cell_metrics`). Register a monospace font with
  `HostConfig::with_font`. With a proportional face, each character is
  still placed on its own column.
- After layout, the runtime calls
  `Application::cell_grid_fit_changed(id, CellGridFit)` for a grid node
  that has a stable ID. It reports the columns and rows that fit. Return
  true to rebuild the view; the new grid is drawn on the next frame.
- The box-drawing and block characters, U+2500 to U+259F, are shapes that
  fill the cell. They need no font, they join at every row height and scale,
  and `BOLD` does not change them. See "Box and block characters" below.
- `CellFlags::STRIKETHROUGH` draws a light line at the middle of the
  lowercase letters of the grid's face, across the whole cell, blank cells
  included. It takes the cell's text color.
- The grid is one `ExtendedPaintOp::CellGrid`. The legacy `DisplayList`
  omits it. The renderer draws merged background quads and the box and block
  shapes, then the glyphs, then underlines, strikethroughs and the cursor. It
  keeps shaped rows between frames by content,
  so a frame shapes only rows whose characters, colors or weights changed.
  A scrolled row is reused. `Renderer::cell_grid_rows_shaped` counts the
  shaped rows.
- Build a new `CellGrid` for each screen update. The application toggles
  the cursor to blink it.
- Limits: one `char` per cell (no combining marks), no italic, at most
  `CellGrid::MAX_SIDE` cells per side. The font size does not follow
  `Application::text_scale`. Accessibility does not see the cells; it sees
  the node's label. `CellGrid::text` gives the rows as plain text for that.
  `Runtime::export_dom` omits the grid. The devtools methods `DOM.snapshot`
  and `DOM.query` add its
  [text, size and cursor](devtools-protocol.md#cell-grids-in-dom-results).
  Selection and copy belong to the application.
  See [decision 0003](decisions/0003-terminal-cell-grid.md).

#### Box and block characters

All positions are whole physical pixels, taken from the cell edges that
neighbors share. The light line is the scale rounded to a whole pixel, at
least 1. At scale 1.25 it is 1 pixel; at 1.5 and 2 it is 2 pixels.

| Characters | Drawing |
|---|---|
| Light lines | One light line, centered |
| Heavy lines | Twice the light line |
| Double lines | Two light lines with one light line between them, where a single light line would run |
| Mixed junctions | Each arm keeps its own weight. A single arm runs through a double line when the opposite arm exists. It stops at the near line of a double line that runs past it, and reaches the far line at a corner. Double arms turn into each other, so the inside of `╬`, `╠` and `╔` stays open |
| `╌╍╎╏`, `┄┅┆┇`, `┈┉┊┋` | 2, 3 or 4 dashes in the cell. The gap is a quarter of a period, at least one light line, with half a gap at each end |
| `╭╮╯╰` | A quarter circle with a radius of half the cell width, less the part of a pixel needed to end inside the cell, then straight lines |
| `╱╲╳` | Light lines from corner to corner, cut to the cell. Where two diagonals meet at a corner, the join is thinner than the line |
| `╴╵╶╷` and `╸╹╺╻╼╽╾╿` | Half lines from the center to an edge |
| Eighth and half blocks | The boundary is the rounded eighth of the cell, at least 1 pixel, so complementary blocks share it |
| Quadrants `▖` to `▟` | The halves of the same boundaries |
| `░▒▓` | A flat fill with 25, 50 or 75 percent of the text color's alpha |

A `WIDE` cell draws its shape across both columns. The text of the grid,
from `CellGrid::text`, still holds the character.

## Upstream references

- [Taffy 0.7.7](https://docs.rs/taffy/0.7.7/taffy/) supplies layout and caching.
- [wgpu 24](https://docs.rs/wgpu/24.0.5/wgpu/) supplies native GPU and WebGPU.
- [glyphon 0.8](https://docs.rs/glyphon/0.8.0/glyphon/) supplies GPU text.
- [Material color roles](https://m3.material.io/styles/color/roles) guide the
  initial light/dark palette.

Product positioning is a proposal: see [decision 0001](decisions/0001-positioning.md).

Material components for HTML pages are implemented in `surface-material-tokens`
and `surface-material-html` (HTML builders for all 40 Material 3 families, static
`@layer surface-material` CSS, and strict CSP-safe Light-DOM Custom Elements):
see [Material components for HTML pages](material-web.md).
