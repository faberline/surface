//! Drag, scroll, and pointer bindings.

use super::View;
use crate::{
    nested_touch_route, HorizontalDrag, HorizontalDragSession, HorizontalScroll,
    HorizontalScrollResponse, KeyboardScrollSession, MagnifyInput, NestedSheetBounds,
    NestedSheetEvent, NestedTouchOrder, NestedTouchSession, PointDrag, PointDragLayout,
    PointDragSession, PointerInput, ScrollInput, VerticalDrag, VerticalDragSession, VerticalScroll,
    VerticalScrollResponse,
};
use std::rc::Rc;
use surface::Rect;

impl<M> View<M> {
    /// Track horizontal motion after the pointer passes the drag threshold.
    pub fn on_horizontal_drag(
        self,
        session: HorizontalDragSession,
        update: impl Fn(HorizontalDrag) -> M + 'static,
    ) -> Self {
        self.on_horizontal_drag_with_bounds(session, move |drag, _| update(drag))
    }
    /// Track a horizontal drag and report the region's rendered bounds at
    /// the primary press. The original unclipped bounds stay fixed across
    /// moves, rebuilds, and release or cancellation. Use them when the
    /// gesture's anchor depends on the measured size of a moving region.
    pub fn on_horizontal_drag_with_bounds(
        mut self,
        session: HorizontalDragSession,
        update: impl Fn(HorizontalDrag, Rect) -> M + 'static,
    ) -> Self {
        self.rare_mut()
            .drag_bindings
            .set_horizontal(session, update);
        self
    }

    /// Track vertical motion after the pointer passes the drag threshold.
    /// Use this on a dedicated handle to leave content scrolling separate.
    pub fn on_vertical_drag(
        self,
        session: VerticalDragSession,
        update: impl Fn(VerticalDrag) -> M + 'static,
    ) -> Self {
        self.on_vertical_drag_with_bounds(session, move |drag, _| update(drag))
    }

    /// Track a vertical drag and report the region's rendered bounds at the
    /// primary press. The original unclipped bounds stay fixed across moves,
    /// rebuilds, and release or cancellation. When the region has both bindings,
    /// the dominant axis at the drag threshold chooses one gesture.
    pub fn on_vertical_drag_with_bounds(
        mut self,
        session: VerticalDragSession,
        update: impl Fn(VerticalDrag, Rect) -> M + 'static,
    ) -> Self {
        self.rare_mut().drag_bindings.set_vertical(session, update);
        self
    }

    /// Capture a primary pointer's two coordinates in this view. A tap
    /// releases over the same visible owner. A drag beyond the threshold
    /// keeps the down-time bounds and can continue outside the view.
    /// This binding owns physical release and takes precedence over axis
    /// bindings on the same view. Point events preserve current focus.
    /// Returning `None` sends no message.
    pub fn on_point_drag_with_bounds(
        mut self,
        session: PointDragSession,
        update: impl Fn(PointDrag, Rect) -> Option<M> + 'static,
    ) -> Self {
        self.rare_mut()
            .drag_bindings
            .set_point(session, None, move |event, bounds, _| update(event, bounds));
        self
    }

    /// Capture a point drag and measure selected stable IDs after each render.
    /// The update from pointer down receives the original owner bounds and
    /// the latest successfully rendered geometry. This covers a scroll between
    /// the last move and release, including when a rebuild has retired the
    /// live layout. Retain the session and change it to replace the operation.
    pub fn on_point_drag_with_layout(
        mut self,
        session: PointDragSession,
        ids: Rc<[String]>,
        update: impl Fn(PointDrag, Rect, &PointDragLayout) -> Option<M> + 'static,
    ) -> Self {
        self.rare_mut().drag_bindings.set_point(
            session,
            Some(ids),
            move |event, bounds, layout| update(event, bounds, layout?),
        );
        self
    }

    /// Keep a scroll container pinned to its bottom while it is at the bottom.
    /// It follows new content, stops when the user scrolls up (or a focus
    /// reveal moves it), and resumes when it is back at the bottom. The node
    /// needs `clip(true)` and a stable id. Without `clip` the flag is ignored.
    pub fn stick_to_bottom(mut self, on: bool) -> Self {
        self.stick = on;
        self
    }

    /// Let Up, Down, Page Up, Page Down, Home and End scroll this container
    /// vertically while it has keyboard focus. The node must be a group or a
    /// list with `clip(true)`, a stable ID and a tab index. A page is the
    /// visible height of the container. Other roles ignore the flag.
    ///
    /// The container takes the keys while its content is taller than it,
    /// also at the top and at the bottom. It does not pass them to an outer
    /// scroller. Content that fits leaves the keys to focus navigation.
    ///
    /// The sizes of the last rendered frame decide this. Between a view
    /// rebuild and the next layout they can be one frame old. So when a
    /// rebuild has just made the content fit, the container still takes a
    /// key before the next layout, and that key does not scroll. When a
    /// rebuild has just made the content taller than the container, a key
    /// before the next layout still goes to focus navigation.
    ///
    /// A key scrolls at the next layout. It survives a view rebuild while
    /// the container keeps keyboard focus and its stable ID. A failed
    /// rebuild, a focus change or a modal drops it.
    pub fn keyboard_scroll(mut self, on: bool) -> Self {
        self.rare_mut().keyboard_scroll.on = on;
        self
    }

    /// Scroll a clipped descendant with the same keys while this group or
    /// list has keyboard focus. Both nodes need stable IDs. The target must
    /// be enabled, visible and in the same modal scope, and its content must
    /// be taller than its viewport. The target takes precedence over
    /// `keyboard_scroll` if both are set.
    ///
    /// The same rule holds as for `keyboard_scroll`: the owner takes the
    /// keys also when the target is at its top or at its bottom, and does
    /// not pass them to an outer scroller.
    pub fn keyboard_scroll_target(mut self, target: impl Into<String>) -> Self {
        self.rare_mut().keyboard_scroll.target = Some(target.into());
        self
    }

    /// Name one logical scroller. First set `keyboard_scroll` or
    /// `keyboard_scroll_target`. For a descendant target, put the same
    /// session on the focused owner and on the target.
    ///
    /// Without a session the stable IDs are the identity of the scroller: a
    /// scroll key that is not yet rendered survives a view rebuild if the
    /// IDs stay. With a session the key survives only while the same session
    /// is in the view. Use one when the IDs can stay while the content
    /// behind them is replaced, and for `Queue::scroll_page`.
    ///
    /// The app owns the session. Replace it when either node is replaced,
    /// even if the stable ID stays. The keys still use the geometry of the
    /// next layout. A failed rebuild, a focus change or a modal drops them.
    pub fn keyboard_scroll_session(mut self, session: KeyboardScrollSession) -> Self {
        self.rare_mut().keyboard_scroll.session = Some(session);
        self
    }

    /// Request a follow-up frame after the window viewport changes or layout
    /// applies a new scroll offset. The application's frame callback can then
    /// read the updated geometry. Offset changes need a clipped view with a
    /// stable ID.
    pub fn observe_scroll_geometry(mut self) -> Self {
        self.observe_scroll_geometry = true;
        self
    }

    /// Keep newly focused content above a bottom overlay in this scroll area.
    pub fn scroll_reveal_bottom_inset(mut self, inset: f32) -> Self {
        self.node = self.node.scroll_reveal_bottom_inset(inset);
        self
    }

    /// Let a clipped view with a stable ID take part of a vertical wheel or
    /// trackpad scroll. Return `None` to leave the whole delta with the view.
    /// Only the enabled scroll target in the current interaction scope receives
    /// the hook. It runs for nonzero finite vertical deltas, even at either
    /// end of the scroll range. Nested scroll targets do not bubble the event.
    pub fn on_vertical_scroll(
        self,
        handler: impl Fn(VerticalScroll) -> Option<VerticalScrollResponse<M>> + 'static,
    ) -> Self {
        self.on_vertical_scroll_with_focus(move |scroll, _| handler(scroll))
    }

    /// Like [`Self::on_vertical_scroll`], with the stable ID of the current
    /// focus target when there is one. The focus target may be outside the
    /// scroll view, for example in a toolbar beside it.
    pub fn on_vertical_scroll_with_focus(
        mut self,
        handler: impl Fn(VerticalScroll, Option<&str>) -> Option<VerticalScrollResponse<M>> + 'static,
    ) -> Self {
        self.vertical_scroll = Some(Rc::new(handler));
        self
    }

    /// Handle the horizontal wheel delta over this clipped view with a stable ID.
    /// The handler also receives the current focus ID, if there is one.
    /// Nested clip masks do not take horizontal input away from this handler.
    /// Vertical input can still reach a scrollable child or a clipped ancestor.
    /// Attach a vertical hook here to handle both axes on this view.
    /// Return `None` to use the runtime's ordinary horizontal scrolling.
    pub fn on_horizontal_scroll(
        mut self,
        handler: impl Fn(HorizontalScroll, Option<&str>) -> Option<HorizontalScrollResponse<M>>
            + 'static,
    ) -> Self {
        self.horizontal_scroll = Some(Rc::new(handler));
        self
    }
    /// Handle trackpad magnify input over this node. The node needs a stable ID.
    pub fn on_magnify(mut self, handler: impl Fn(MagnifyInput) -> Option<M> + 'static) -> Self {
        self.rare_mut().gestures.magnify = Some(Rc::new(handler));
        self
    }
    /// Handle wheel input over this node, including modifier keys. Return
    /// `None` to use the ordinary scroll route. The node needs a stable ID.
    pub fn on_scroll_input(mut self, handler: impl Fn(ScrollInput) -> Option<M> + 'static) -> Self {
        self.rare_mut().gestures.scroll = Some(Rc::new(handler));
        self
    }
    /// Handle raw pointer events (`Down`, `Move`, `Up`, `Cancel`) on this node,
    /// including non-primary buttons, modifier keys, and multi-click counts.
    ///
    /// Returning `Some(message)` consumes the event — on `Down`, this captures
    /// subsequent `Move` and `Up` events directly, bypassing the 6px drag slop
    /// threshold. Returning `None` declines the event so ordinary `PointDrag`,
    /// `on_press`, or `on_context_menu` handling proceeds.
    pub fn on_pointer_input(
        mut self,
        handler: impl Fn(PointerInput) -> Option<M> + 'static,
    ) -> Self {
        self.rare_mut().pointer_input = Some(Rc::new(handler));
        self
    }
    /// Opt in to sharing a vertical touch with one descendant scroll region.
    /// Retain the session across rebuilds for the same operation.
    /// Both views need stable IDs. Existing horizontal touch owners and
    /// explicit drags keep priority. Sheet position increases upward;
    /// release velocity points down. A failed rebuild ends the contact.
    /// After a failed preview, a later successful rebuild sends Cancel to
    /// the same session. An already-delivered End is not retried.
    /// A replacement session or a new contact receives no old cancellation.
    /// Application updates are not rolled back when a rebuild fails.
    pub fn on_nested_vertical_touch(
        self,
        session: NestedTouchSession,
        child_id: impl Into<String>,
        bounds: NestedSheetBounds,
        update: impl Fn(NestedSheetEvent) -> M + 'static,
    ) -> Self {
        self.on_nested_vertical_touch_with_order(
            session,
            child_id,
            bounds,
            NestedTouchOrder::default(),
            update,
        )
    }

    /// Share touch with an explicit movement order. `SheetFirst` permits the
    /// declared child to retain a wheel handler; touch never calls that handler.
    pub fn on_nested_vertical_touch_with_order(
        self,
        session: NestedTouchSession,
        child_id: impl Into<String>,
        bounds: NestedSheetBounds,
        order: NestedTouchOrder,
        update: impl Fn(NestedSheetEvent) -> M + 'static,
    ) -> Self {
        self.on_nested_vertical_touch_with_scroll(
            session,
            child_id,
            bounds,
            order,
            move |event, _, _| update(event),
        )
    }

    /// Share touch and report actual movement in the child scroll region.
    ///
    /// On preview or release, the callback receives the previous offset,
    /// the applied delta and the current limit. A canceled contact receives
    /// no scroll sample. The last argument is the focused stable ID, if any.
    pub fn on_nested_vertical_touch_with_scroll(
        mut self,
        session: NestedTouchSession,
        child_id: impl Into<String>,
        bounds: NestedSheetBounds,
        order: NestedTouchOrder,
        update: impl Fn(NestedSheetEvent, Option<VerticalScroll>, Option<&str>) -> M + 'static,
    ) -> Self {
        self.rare_mut().nested_touch = Some(nested_touch_route::Binding {
            session,
            child: child_id.into(),
            bounds,
            order,
            update: Rc::new(update),
        });
        self
    }

    /// Let nested vertical touch hit testing cross the blank area in this
    /// layout wrapper. Interactive descendants still keep their own hit
    /// targets. Use this on an unpainted, noninteractive overlay wrapper.
    pub fn pass_nested_touch_through_layout(mut self) -> Self {
        self.nested_touch_layout_passthrough = true;
        self
    }

    /// Pan a named, clipped viewport with a primary touch when it overflows
    /// horizontally. A vertical gesture can scroll the nearest ordinary
    /// outer scroll container. A custom vertical scroll handler reserves
    /// that route for wheel or trackpad input. Short taps keep their action.
    ///
    /// Explicit drags, text editing and sliders have priority. Wheel and
    /// accessibility scrolling use their ordinary routes.
    pub fn horizontal_touch_scroll(mut self) -> Self {
        self.horizontal_touch_scroll = true;
        self
    }
    /// Pan this stable, clipped viewport vertically with a touch when it
    /// overflows. Short contacts keep their ordinary tap action. Explicit
    /// drags, editors, sliders and custom vertical scroll owners take priority.
    /// Wheel and accessibility scrolling keep their existing behavior.
    pub fn vertical_touch_scroll(mut self) -> Self {
        self.vertical_touch_scroll = true;
        self
    }

    /// Share a horizontal drag with one ordinary vertical scroll descendant.
    /// Keep the drag session and both stable IDs across rebuilds.
    pub fn horizontal_drag_vertical_touch(
        mut self,
        session: HorizontalDragSession,
        child_id: impl Into<String>,
    ) -> Self {
        self.rare_mut().drag_vertical_touch = Some((session, child_id.into()));
        self
    }
}
