# Scrollbars

Overflowing scroll containers paint overlay scrollbars inside the display list and handle thumb drag and track paging inside `Runtime` without platform dependencies.

## Geometry rules

- Pure functions in `surface::scrollbar` (`scrollbar_layout`, `page_offset`, `drag_offset`) compute bar geometry from `MicroDom`, `ComputedDom`, and `ScrollbarMetrics` (default: `thickness = 10.0`, `min_thumb = 24.0`, `page_fraction = 0.9`).
- Content extent reuses `surface::scroll_extent` (which skips `Position::Fixed` children and fitted absolute overlays).
- The viewport rectangle is the scroller's `bounds` inset by `border_width`.
- An axis shows a bar only when `extent - bounds_len > 0.5` px.
- The vertical track occupies the right strip (`width = thickness`) and the horizontal track occupies the bottom strip (`height = thickness`). When both bars are present, each track shortens by `thickness` so they do not overlap.
- Thumb length is `clamp(track_len * bounds_len / extent, min(min_thumb, track_len), track_len)`.
- Thumb position maps `offset` in `[0, max_offset]` linearly onto `[0, track_len - thumb_len]`.

## Paint rules

- `DisplayList::compile_with_scrollbars` (and `compile_attributed_with_scrollbars`) emits scrollbar quads after the scroller's last non-fixed descendant in `paint_order`, clipped to `bounds ∩ clip` of the scroller.
- Each bar paints a track `PaintOp::Quad` followed by a thumb `PaintOp::Quad`, both with `radius = thickness / 2` and the scroller's `foreground` RGB:
  - Track base alpha: `0x1F`
  - Thumb base alpha: `0x80` (idle), `0xB0` (hover), `0xCC` (drag)
  - Both alphas scale by `entry.alpha / 255` with rounded integer division `(base * alpha + 127) / 255`. Zero alpha emits nothing.
- In attributed compilation, every scrollbar op is owned by the scroller `NodeId`.
- Existing `compile`, `compile_with_text`, `compile_with_interaction`, and `compile_attributed` entry points keep their signatures and produce byte-identical output.

## Input rules

- Scrollbar pointer routing runs before normal pointer dispatch in `Runtime`.
- Hit-testing inspects the topmost painted node at the pointer (respecting modal scope, `Position::Fixed` overlays, and nested scrollers). A descendant button over the track still yields to the scroller's track, while a fixed dialog or out-of-scope modal blocks it.
- `PointerDown` on a thumb starts a drag without changing focus or `pressed`. `PointerMove` computes `drag_offset` solely from the geometry saved at `PointerDown` (independent of intermediate re-render timing). `PointerLeave` does not end a drag. `PointerUp` and `Cancel` end the drag and keep the current offset. Removing the scroller on rebuild ends the drag without error.
- `PointerDown` on a track outside the thumb pages one `page_fraction * viewport` toward the pointer, clamped to `[0, max_offset]`, without changing focus.

## Visibility and timing

- `Runtime::set_scrollbar_visibility(ScrollbarVisibility::{Auto, Always, Never})` configures visibility globally (default `Auto`).
- `Always` paints every overflowing scroller at full alpha. `Never` paints no scrollbars and ignores scrollbar pointer input.
- `Auto` shows a scroller at alpha `255` while hovered, dragged, or within `1000 ms` of activity (wheel, track click, drag, or track hover), then fades linearly to `0` over `200 ms` using the injected clock (`Runtime::set_time`). No `Instant`, `SystemTime`, threads, or timers are used.
- When no clock has ever been set, `Auto` shows active scrollbars without fading.
- Under `reduced_motion`, `Auto` steps from `255` to `0` at `1000 ms`.
- `Runtime::needs_frame()` returns `true` while any `Auto` scrollbar is inside its hold or fade window (including under reduced motion), and `false` once hidden or at rest.
