# Context menu

An app reacts to a right click with `View::on_context_menu` and opens a
menu itself. Surface has no menu API for this: use `Theme::menu_at`.

## The pattern

```rust
View::new(row).on_context_menu(|p| Msg::OpenMenu(p.x, p.y))
```

- The handler gets a `PointerPoint { x, y }` in logical pixels, window
  coordinates. It returns the message to post.
- The runtime hit-tests the point and walks up from the hit node to the
  nearest ancestor that has a handler.
- `update` stores the point. `view` renders `theme.menu_at(.., (x, y),
  items, Msg::CloseMenu)` while it is set. `menu_at` is modal, so a press
  outside it and Escape dismiss it.
- A secondary press does not set pressed, hovered or focus, does not move a
  text cursor and does not start a drag. It cannot activate a control.
- It does end an IME composition (the same as a left press does), because
  a menu that opens takes focus from the field. The preedit text is dropped.
- With a menu open, a secondary press outside it dismisses the menu and
  posts no context message. Inside it, nothing happens.
- **Viewport collision flip (issue 109)**: `menu_at` places the menu with
  `place_menu_at_point` at the pointer `(x, y)` inside the window viewport.
  Without `MenuAtOptions::with_viewport`, it reads the viewport the runtime
  reported to the view being built (`surface_app::view_viewport`), and the
  runtime rebuilds the view when the window is resized. Near the bottom or
  trailing window edge the menu flips (`Below ↔ Above`,
  `Trailing ↔ Leading`), stays inside the `8 dp` safe inset, and scrolls
  internally if rows exceed the available height. Pass `with_viewport` only
  to place the menu in a region smaller than the window.
- **Keyboard and typeahead**: `ArrowDown`/`ArrowUp`, `Home`/`End`, and a
  **500 ms typeahead** prefix buffer across enabled `MenuItem` rows. The
  buffer is kept per menu ID, so typing `d`, `e` reaches "Delete" even though
  each focus change rebuilds the view. To own it, keep a
  `SharedMenuTypeahead` (`MenuTypeahead::shared()`) in the model and use
  `menu_at_with_typeahead_state` or `command_menu_at_with_typeahead_state`.
  The buffer times out with the host clock (`Runtime::set_time`); it never
  calls `std::time::Instant::now` on `wasm32-unknown-unknown`.
- **Density and focus restore**: `menu_at` inherits `Theme::with_density`
  (rows scale from `48 dp` at `Standard` down to `36 dp` at `Density::Dense`,
  with a `32 dp` clamp floor; `MenuAtOptions::density` overrides one menu),
  isolates Escape from enclosing layers, and restores focus (`restore_focus_to`)
  on dismissal. See the
  [MD3 UX Contract](md3-ux-contract.md#pillar-5-overlays-viewport-collision-flip-typeahead--focus-lifecycle).

## Which button is secondary (native hosts)

`crates/surface-platform/src/pointer_route.rs` decides, in a pure function
that runs without a window:

| Input | Result |
| --- | --- |
| Right press | `Event::SecondaryDown`; the release is dropped |
| Left press with Control held, on macOS | `Event::SecondaryDown`; the release is dropped, even if Control was released first |
| Left press with Control held, other systems | plain `PointerDown` |
| Plain left press and release | `PointerDown`, `PointerUp` |
| Middle and other buttons | dropped |

Touch is unchanged. There is no long press.

## Web

The web host sends no secondary press and adds no `contextmenu` listener
(decision 0001 D-B). A right click on the web build shows the browser menu.
