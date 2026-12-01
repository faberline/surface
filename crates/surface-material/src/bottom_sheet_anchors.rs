use surface_app::{
    AnimationUpdate, NestedSheetBounds, NestedSheetEvent, NestedTouchSession, VerticalDrag,
    VerticalDragSession, View,
};

use crate::{
    bottom_sheet::SheetPlacement,
    motion::{duration, easing},
    shape::LayoutDirection,
    BottomSheetContent, BottomSheetHeights, BottomSheetOptions, BottomSheetPlacement,
    BottomSheetPresentation, BottomSheetState, PlacedBottomSheetOptions, Theme,
};

const FLING_SPEED: f32 = 500.;

/// An opt-in resting position, independent of the legacy sheet state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BottomSheetAnchor {
    Closed,
    Peek,
    PartiallyExpanded,
    Expanded,
}

/// Existing height limits and an optional distinct intermediate height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BottomSheetAnchors {
    heights: BottomSheetHeights,
    partial: Option<f32>,
    partial_fallback: BottomSheetAnchor,
}
impl BottomSheetAnchors {
    /// Omit the intermediate anchor when it is nonfinite or outside the open interval.
    pub fn new(heights: BottomSheetHeights, partial: Option<f32>) -> Self {
        let finite = partial.filter(|h| h.is_finite());
        let partial_fallback = if heights.peek() == heights.expanded()
            || finite.is_some_and(|h| h >= heights.expanded())
        {
            BottomSheetAnchor::Expanded
        } else {
            BottomSheetAnchor::Peek
        };
        let partial = finite
            .map(|h| h.clamp(heights.peek(), heights.expanded()))
            .filter(|h| *h > heights.peek() && *h < heights.expanded());
        Self {
            heights,
            partial,
            partial_fallback,
        }
    }
    pub fn partial(self) -> Option<f32> {
        self.partial
    }
    pub fn canonical(self, anchor: BottomSheetAnchor) -> BottomSheetAnchor {
        match anchor {
            BottomSheetAnchor::PartiallyExpanded if self.partial.is_none() => self.partial_fallback,
            BottomSheetAnchor::Peek if self.heights.peek() == self.heights.expanded() => {
                BottomSheetAnchor::Expanded
            }
            other => other,
        }
    }
    pub fn height(self, anchor: BottomSheetAnchor) -> f32 {
        match self.canonical(anchor) {
            BottomSheetAnchor::Closed => 0.,
            BottomSheetAnchor::Peek => self.heights.peek(),
            BottomSheetAnchor::PartiallyExpanded => self.partial.expect("canonical partial anchor"),
            BottomSheetAnchor::Expanded => self.heights.expanded(),
        }
    }
}

struct Settle {
    from: f32,
    to: f32,
    intent: Option<BottomSheetAnchor>,
    start_ms: Option<f64>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragSource {
    Handle,
    Content,
}

/// Tracks visible height and pointer motion for one bottom sheet.
///
/// The application owns the sheet state. Call [Self::set_state] when it
/// changes, pass handle drag events to [Self::apply], and commit the state
/// returned by [Self::advance] in the same update. Start again from the
/// committed state when the presentation or viewport heights change.
pub struct AnchoredBottomSheetMotion {
    state: BottomSheetAnchor,
    heights: BottomSheetAnchors,
    presentation: BottomSheetPresentation,
    height: f32,
    session: VerticalDragSession,
    nested_session: NestedTouchSession,
    drag_source: Option<DragSource>,
    settle: Option<Settle>,
}

impl AnchoredBottomSheetMotion {
    pub fn new(
        state: BottomSheetAnchor,
        heights: BottomSheetAnchors,
        presentation: BottomSheetPresentation,
    ) -> Self {
        let state = heights.canonical(state);
        Self {
            state,
            heights,
            presentation,
            height: heights.height(state),
            session: VerticalDragSession::new(),
            nested_session: NestedTouchSession::new(),
            drag_source: None,
            settle: None,
        }
    }

    /// Animate to a new application state from the current visible height.
    pub fn set_state(&mut self, state: BottomSheetAnchor) {
        let state = self.heights.canonical(state);
        if self.state != state {
            self.state = state;
            self.settle_to(state, None);
        }
    }

    pub fn state(&self) -> BottomSheetAnchor {
        self.state
    }

    pub fn visible_height(&self) -> f32 {
        self.height
    }

    pub fn is_dragging(&self) -> bool {
        self.drag_source.is_some()
    }

    pub fn is_settling(&self) -> bool {
        self.settle.is_some()
    }

    /// Track a vertical drag on the handle. Positive displacement means down.
    pub fn apply(&mut self, event: VerticalDrag) {
        if !self.accepts_drag(DragSource::Handle) {
            return;
        }
        match event {
            VerticalDrag::Move { delta_y } if delta_y.is_finite() => {
                self.drag_source = Some(DragSource::Handle);
                self.height = self.preview_height(delta_y);
            }
            VerticalDrag::End {
                delta_y,
                velocity_y,
            } if delta_y.is_finite() => {
                self.height = self.preview_height(delta_y);
                self.end_drag(velocity_y);
            }
            VerticalDrag::Cancel | VerticalDrag::End { .. } if self.is_dragging() => {
                self.settle_to(self.state, None);
            }
            _ => {}
        }
    }

    /// Pass the nested content events from [Theme::bottom_sheet_with_nested_touch].
    /// The position is the visible height after scroll consumption.
    pub fn apply_nested_touch(&mut self, event: NestedSheetEvent) {
        if !self.accepts_drag(DragSource::Content) {
            return;
        }
        match event {
            NestedSheetEvent::Preview { position, .. } if position.is_finite() => {
                self.drag_source = Some(DragSource::Content);
                self.height = self.clamp_drag_height(position);
            }
            NestedSheetEvent::End {
                position,
                velocity_y,
            } if position.is_finite() => {
                self.height = self.clamp_drag_height(position);
                self.end_drag(velocity_y);
            }
            NestedSheetEvent::Cancel | NestedSheetEvent::End { .. } if self.is_dragging() => {
                self.settle_to(self.state, None);
            }
            _ => {}
        }
    }

    fn accepts_drag(&self, source: DragSource) -> bool {
        self.state != BottomSheetAnchor::Closed
            && !self.is_settling()
            && self.drag_source.is_none_or(|active| active == source)
    }

    fn end_drag(&mut self, velocity_y: f32) {
        let target = self.drag_target(velocity_y);
        self.settle_to(target, (target != self.state).then_some(target));
    }

    /// Advance the animation. Reduce Motion settles on the next frame.
    pub fn advance(
        &mut self,
        now_ms: Option<f64>,
        reduced_motion: bool,
    ) -> (AnimationUpdate, Option<BottomSheetAnchor>) {
        let Some(settle) = &mut self.settle else {
            return (AnimationUpdate::default(), None);
        };
        if let Some(now) = now_ms.filter(|time| time.is_finite() && !reduced_motion) {
            let start = *settle.start_ms.get_or_insert(now);
            let opening = settle.to > settle.from;
            // The MDC v1.14.0 bottom sheet uses medium4 for entering and
            // medium3 for exiting, with the emphasized easing curve.
            let duration = if opening {
                duration::MEDIUM4
            } else {
                duration::MEDIUM3
            };
            let elapsed = (now - start).max(0.);
            if elapsed < f64::from(duration) && settle.from != settle.to {
                let fraction =
                    easing::emphasized_path_sample((elapsed / f64::from(duration)) as f32);
                let sample = settle.from + (settle.to - settle.from) * fraction;
                let height = if opening {
                    self.height.max(sample)
                } else {
                    self.height.min(sample)
                };
                let rebuild = self.height != height;
                self.height = height;
                return (
                    AnimationUpdate {
                        rebuild,
                        request_next: true,
                    },
                    None,
                );
            }
        }
        self.height = settle.to;
        let intent = settle.intent;
        self.settle = None;
        if let Some(state) = intent {
            self.state = state;
        }
        (
            AnimationUpdate {
                rebuild: true,
                request_next: false,
            },
            intent,
        )
    }

    fn preview_height(&self, delta_y: f32) -> f32 {
        self.clamp_drag_height(self.heights.height(self.state) - delta_y)
    }

    fn clamp_drag_height(&self, height: f32) -> f32 {
        let bounds = self.nested_bounds();
        height.clamp(bounds.min, bounds.max)
    }

    fn nested_bounds(&self) -> NestedSheetBounds {
        use BottomSheetAnchor::{Expanded, Peek};
        NestedSheetBounds {
            position: self.height,
            min: if self.presentation == BottomSheetPresentation::Standard {
                self.heights.height(Peek)
            } else {
                0.
            },
            max: self.heights.height(Expanded),
        }
    }

    fn drag_target(&self, velocity_y: f32) -> BottomSheetAnchor {
        use BottomSheetAnchor::{Closed, Expanded, Peek};
        let modal = self.presentation == BottomSheetPresentation::Modal;
        let peek = self.heights.height(Peek) < self.heights.height(Expanded);
        let mut anchors = Vec::with_capacity(4);
        if modal {
            anchors.push(Closed);
        }
        if peek {
            anchors.push(Peek);
        }
        if self.heights.partial().is_some() {
            anchors.push(BottomSheetAnchor::PartiallyExpanded);
        }
        anchors.push(Expanded);
        let velocity_y = if velocity_y.is_finite() {
            velocity_y
        } else {
            0.
        };
        let height = |state| self.heights.height(state);
        if velocity_y > FLING_SPEED {
            return anchors
                .iter()
                .rev()
                .copied()
                .find(|state| height(*state) <= self.height)
                .unwrap_or(anchors[0]);
        }
        if velocity_y < -FLING_SPEED {
            return anchors
                .iter()
                .copied()
                .find(|state| height(*state) >= self.height)
                .unwrap_or(Expanded);
        }
        anchors
            .iter()
            .copied()
            .min_by(|left, right| {
                (height(*left) - self.height)
                    .abs()
                    .total_cmp(&(height(*right) - self.height).abs())
                    .then_with(|| (*right == self.state).cmp(&(*left == self.state)))
            })
            .unwrap_or(self.state)
    }

    fn settle_to(&mut self, target: BottomSheetAnchor, intent: Option<BottomSheetAnchor>) {
        self.session = VerticalDragSession::new();
        self.nested_session = NestedTouchSession::new();
        self.drag_source = None;
        let to = self.heights.height(target);
        self.settle = (self.height != to || intent.is_some()).then_some(Settle {
            from: self.height,
            to,
            intent,
            start_ms: None,
        });
    }
}

impl Theme {
    /// Show the caller's bottom sheet motion and bind vertical pointer drag
    /// to its handle. Keep the supplied heights fitted to the layout and
    /// shared with the motion state. The content scrolls independently.
    pub fn bottom_sheet_with_anchors<M: Clone>(
        &self,
        options: BottomSheetOptions<'_>,
        motion: &AnchoredBottomSheetMotion,
        content: BottomSheetContent<M>,
        on_drag: impl Fn(VerticalDrag) -> M + 'static,
    ) -> View<M> {
        self.bottom_sheet_with_anchors_and_placement(
            options.with_placement(BottomSheetPlacement::Attached),
            motion,
            content,
            on_drag,
        )
    }

    /// Bind anchored motion with explicit placement.
    pub fn bottom_sheet_with_anchors_and_placement<M: Clone>(
        &self,
        options: PlacedBottomSheetOptions<'_>,
        motion: &AnchoredBottomSheetMotion,
        content: BottomSheetContent<M>,
        on_drag: impl Fn(VerticalDrag) -> M + 'static,
    ) -> View<M> {
        self.anchored_bottom_sheet(
            options,
            motion,
            LayoutDirection::LeftToRight,
            content,
            on_drag,
            |sheet| sheet,
        )
    }

    /// Let one vertical touch move the sheet and scroll its content.
    /// Upward movement expands the sheet before scrolling the content.
    /// Downward movement scrolls the content to its start before folding the sheet.
    /// Keep the same motion value across rebuilds for the same operation.
    /// Send the two handlers' events to the corresponding motion methods.
    pub fn bottom_sheet_with_nested_touch<M: Clone>(
        &self,
        options: BottomSheetOptions<'_>,
        motion: &AnchoredBottomSheetMotion,
        direction: LayoutDirection,
        content: BottomSheetContent<M>,
        on_drag: impl Fn(VerticalDrag) -> M + 'static,
        on_nested_touch: impl Fn(NestedSheetEvent) -> M + 'static,
    ) -> View<M> {
        self.bottom_sheet_with_nested_touch_and_placement(
            options.with_placement(BottomSheetPlacement::Attached),
            motion,
            direction,
            content,
            on_drag,
            on_nested_touch,
        )
    }

    /// Bind nested touch and anchored motion with explicit placement.
    pub fn bottom_sheet_with_nested_touch_and_placement<M: Clone>(
        &self,
        options: PlacedBottomSheetOptions<'_>,
        motion: &AnchoredBottomSheetMotion,
        direction: LayoutDirection,
        content: BottomSheetContent<M>,
        on_drag: impl Fn(VerticalDrag) -> M + 'static,
        on_nested_touch: impl Fn(NestedSheetEvent) -> M + 'static,
    ) -> View<M> {
        let id = options.options.id;
        self.anchored_bottom_sheet(options, motion, direction, content, on_drag, |sheet| {
            if motion.accepts_drag(DragSource::Content) {
                sheet.on_nested_vertical_touch(
                    motion.nested_session.clone(),
                    format!("{id}-content"),
                    motion.nested_bounds(),
                    on_nested_touch,
                )
            } else {
                sheet
            }
        })
    }

    fn anchored_bottom_sheet<M: Clone>(
        &self,
        placed: PlacedBottomSheetOptions<'_>,
        motion: &AnchoredBottomSheetMotion,
        direction: LayoutDirection,
        content: BottomSheetContent<M>,
        on_drag: impl Fn(VerticalDrag) -> M + 'static,
        bind_sheet: impl FnOnce(View<M>) -> View<M>,
    ) -> View<M> {
        let mut options = placed.options;
        options.heights = motion.heights.heights;
        let state = match motion.state {
            BottomSheetAnchor::Closed => BottomSheetState::Closed,
            BottomSheetAnchor::Expanded => BottomSheetState::Expanded,
            BottomSheetAnchor::Peek | BottomSheetAnchor::PartiallyExpanded => {
                BottomSheetState::Peek
            }
        };
        self.bottom_sheet_at_height(
            options,
            SheetPlacement {
                state,
                visible_height: motion.height,
                direction,
                placement: placed.placement,
            },
            content,
            |handle| {
                if motion.accepts_drag(DragSource::Handle) {
                    handle.on_vertical_drag(motion.session.clone(), on_drag)
                } else {
                    handle
                }
            },
            bind_sheet,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BottomSheetAnchor::{Closed, Expanded, PartiallyExpanded, Peek};
    use BottomSheetPresentation::{Modal, Standard};

    fn anchors() -> BottomSheetAnchors {
        BottomSheetAnchors::new(BottomSheetHeights::new(200., 500.), Some(350.))
    }
    fn release(delta_y: f32, velocity_y: f32) -> VerticalDrag {
        VerticalDrag::End {
            delta_y,
            velocity_y,
        }
    }

    #[test]
    fn partial_is_a_stable_distinct_resting_state() {
        let mut motion = AnchoredBottomSheetMotion::new(Peek, anchors(), Standard);
        motion.apply(release(-145., 0.));
        assert_eq!(motion.advance(None, false).1, Some(PartiallyExpanded));
        assert_eq!(motion.state(), PartiallyExpanded);
        assert_eq!(motion.visible_height(), 350.);
        assert_eq!(motion.advance(None, false).1, None);
        motion.apply(release(10., f32::INFINITY));
        assert_eq!(motion.advance(None, false).1, None);
        assert_eq!(motion.visible_height(), 350.);
        motion.set_state(Closed);
        motion.advance(None, true);
        motion.set_state(PartiallyExpanded);
        motion.advance(None, true);
        assert_eq!(motion.visible_height(), 350.);
    }

    #[test]
    fn short_equal_and_invalid_heights_remove_duplicate_anchor() {
        let equal = BottomSheetAnchors::new(BottomSheetHeights::new(30., 30.), Some(50.));
        assert_eq!(equal.partial(), None);
        assert_eq!(equal.canonical(PartiallyExpanded), Expanded);
        assert_eq!(equal.canonical(Peek), Expanded);
        assert_eq!(equal.height(Expanded), 48.);
        for invalid in [f32::NAN, f32::INFINITY, 200., 100.] {
            let a = BottomSheetAnchors::new(BottomSheetHeights::new(200., 500.), Some(invalid));
            assert_eq!(a.partial(), None);
            assert_eq!(a.canonical(PartiallyExpanded), Peek);
        }
        for high in [500., 600.] {
            let a = BottomSheetAnchors::new(BottomSheetHeights::new(200., 500.), Some(high));
            assert_eq!(a.partial(), None);
            assert_eq!(a.canonical(PartiallyExpanded), Expanded);
        }
    }

    #[test]
    fn standard_drag_stops_at_peek_modal_can_close_and_cancel_returns_partial() {
        for (mode, expected) in [(Standard, Peek), (Modal, Closed)] {
            let mut m = AnchoredBottomSheetMotion::new(PartiallyExpanded, anchors(), mode);
            m.apply(release(900., 700.));
            assert_eq!(m.advance(None, true).1, Some(expected));
        }
        let mut m = AnchoredBottomSheetMotion::new(PartiallyExpanded, anchors(), Modal);
        m.apply(VerticalDrag::Move { delta_y: 90. });
        m.apply(VerticalDrag::Cancel);
        assert_eq!(m.advance(None, true).1, None);
        assert_eq!(m.state(), PartiallyExpanded);
        assert_eq!(m.visible_height(), 350.);
    }

    #[test]
    fn nested_touch_supplies_visible_height_and_cancel_restores_its_anchor() {
        let mut motion = AnchoredBottomSheetMotion::new(PartiallyExpanded, anchors(), Standard);
        motion.apply_nested_touch(NestedSheetEvent::Preview {
            position: 420.,
            velocity_y: -30.,
        });
        assert_eq!(motion.visible_height(), 420.);
        assert!(motion.is_dragging());
        motion.apply(VerticalDrag::Move { delta_y: 100. });
        assert_eq!(motion.visible_height(), 420.);
        motion.apply_nested_touch(NestedSheetEvent::Cancel);
        assert_eq!(motion.advance(None, true).1, None);
        assert_eq!(motion.visible_height(), 350.);
        assert!(!motion.is_dragging());
    }

    #[test]
    fn nested_release_respects_direction_and_standard_keeps_its_peek() {
        let mut motion = AnchoredBottomSheetMotion::new(PartiallyExpanded, anchors(), Standard);
        let release = |position, velocity_y| NestedSheetEvent::End {
            position,
            velocity_y,
        };
        motion.apply_nested_touch(release(440., -600.));
        assert_eq!(motion.advance(None, true).1, Some(Expanded));
        assert_eq!(motion.visible_height(), 500.);
        motion.apply_nested_touch(release(0., 600.));
        assert_eq!(motion.advance(None, true).1, Some(Peek));
        assert_eq!(motion.visible_height(), 200.);

        let mut modal = AnchoredBottomSheetMotion::new(PartiallyExpanded, anchors(), Modal);
        modal.apply_nested_touch(release(0., 600.));
        assert_eq!(modal.advance(None, true).1, Some(Closed));
        assert_eq!(modal.visible_height(), 0.);
    }

    #[test]
    fn partial_settle_uses_emphasized_path_and_reduced_motion() {
        let mut m = AnchoredBottomSheetMotion::new(Peek, anchors(), Standard);
        m.set_state(PartiallyExpanded);
        assert!(m.advance(Some(1000.), false).0.request_next);
        assert!(m.advance(Some(1040.), false).0.request_next);
        assert!((m.visible_height() - (200. + 150. * 0.093_479_87)).abs() < 0.015);
        let (done, intent) = m.advance(Some(1041.), true);
        assert!(done.rebuild && !done.request_next);
        assert_eq!(intent, None);
        assert_eq!(m.visible_height(), 350.);
    }
}
