//! A captured horizontal gesture for a fixed tab bar's page area.

use surface::{Insets, Length, Node, Role, Style};
use surface_app::{
    AnimationFrame, AnimationUpdate, HorizontalDrag, HorizontalDragSession, SpatialMotion, View,
};

use super::{TabPanelEntry, Theme};
use crate::shape::LayoutDirection;

const TURN_FRACTION: f32 = 0.25;
const MAX_TURN_DISTANCE: f32 = 96.;
const MIN_FLICK_DISTANCE: f32 = 28.;
const FLICK_SPEED: f32 = 600.;

/// The horizontal gesture and the page area's width when the press began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabPageSwipeInput {
    pub drag: HorizontalDrag,
    pub width: f32,
}

/// Accessible identity of the active panel and its fixed tab bar.
#[derive(Clone, Copy, Debug)]
pub struct SwipeableTabPanelOptions<'a> {
    pub id: &'a str,
    pub tablist_id: &'a str,
    pub tab_id: &'a str,
    pub entry: TabPanelEntry,
    /// A stable focus target if an outgoing page control is removed.
    /// By default focus returns to the outgoing page's tab.
    pub focus_fallback: Option<&'a str>,
}

#[derive(Default)]
struct PagePose {
    offset: f32,
    neighbor: Option<String>,
}

struct PageDrag {
    selected: String,
    direction: LayoutDirection,
    width: f32,
}

struct PendingTurn {
    from: String,
    to: String,
    incoming: f32,
}

/// Retain one controller for a fixed tab bar's page area.
///
/// A drag can show one passive preview. The application owns selection and
/// accepts a request by updating its selected ID. A short or canceled drag
/// returns the current panel to rest. Reduced Motion skips visual travel.
#[derive(Default)]
pub struct TabPageSwipe {
    session: HorizontalDragSession,
    gesture: Option<PageDrag>,
    current: Option<String>,
    pose: PagePose,
    settle: Option<SpatialMotion>,
    pending: Option<PendingTurn>,
    reduced_motion: bool,
}

impl TabPageSwipe {
    /// The visible neighbor to draw as a passive preview, if any.
    pub fn preview_tab(&self) -> Option<&str> {
        self.pose.neighbor.as_deref()
    }

    /// Physical horizontal offset of the active page, in page widths.
    pub fn offset(&self) -> f32 {
        self.pose.offset
    }

    /// Forward an input from the page area. Supply the tab IDs and disabled
    /// flags in authored order. A qualifying release requests one enabled tab.
    pub fn apply<'a>(
        &mut self,
        input: TabPageSwipeInput,
        selected: &'a str,
        direction: LayoutDirection,
        tabs: impl IntoIterator<Item = (&'a str, bool)>,
    ) -> Option<&'a str> {
        if matches!(input.drag, HorizontalDrag::Cancel) {
            self.gesture = None;
            self.return_to_rest();
            return None;
        }
        if self.pending.is_some()
            || !input.width.is_finite()
            || input.width <= 0.
            || self.current.as_deref().is_some_and(|id| id != selected)
        {
            return None;
        }
        let gesture = self.gesture.get_or_insert_with(|| PageDrag {
            selected: selected.to_owned(),
            direction,
            width: input.width,
        });
        if (gesture.selected.as_str(), gesture.direction, gesture.width)
            != (selected, direction, input.width)
        {
            self.gesture = None;
            self.return_to_rest();
            return None;
        }
        let (delta, velocity) = match input.drag {
            HorizontalDrag::Move { delta_x } => (delta_x, None),
            HorizontalDrag::End {
                delta_x,
                velocity_x,
            } => (delta_x, Some(velocity_x)),
            _ => return None,
        };
        let toward_next = (delta < 0.) == (direction == LayoutDirection::LeftToRight);
        let neighbor = (delta.is_finite() && delta != 0.)
            .then(|| destination(tabs, selected, toward_next))
            .flatten();
        let fraction = (delta / input.width).clamp(-1., 1.);
        match velocity {
            None => {
                self.settle = None;
                if !self.reduced_motion {
                    self.pose = match neighbor {
                        Some(id) => PagePose {
                            offset: fraction,
                            neighbor: Some(id.to_owned()),
                        },
                        None => PagePose::default(),
                    };
                }
                None
            }
            Some(velocity) => {
                self.gesture = None;
                let threshold = (input.width * TURN_FRACTION).min(MAX_TURN_DISTANCE);
                let flick = delta.abs() >= MIN_FLICK_DISTANCE
                    && velocity.is_finite()
                    && velocity.signum() == delta.signum()
                    && velocity.abs() >= FLICK_SPEED;
                let accepted = neighbor.filter(|_| delta.abs() >= threshold || flick);
                if let Some(id) = accepted {
                    self.pending = Some(PendingTurn {
                        from: selected.to_owned(),
                        to: id.to_owned(),
                        incoming: fraction - fraction.signum(),
                    });
                } else {
                    self.return_to_rest();
                }
                accepted
            }
        }
    }

    /// Settle after a release and track the app's accepted selection.
    /// Call this from the application's animation hook.
    pub fn advance(&mut self, frame: &AnimationFrame<'_>, selected: &str) -> AnimationUpdate {
        let prior = self.pose.offset;
        let prior_neighbor = self.pose.neighbor.is_some();
        let clock = frame
            .now_ms
            .filter(|now| now.is_finite() && !frame.reduced_motion);
        self.reduced_motion = clock.is_none();
        if let Some(turn) = self.pending.take() {
            if selected == turn.to {
                self.pose = PagePose {
                    offset: turn.incoming,
                    neighbor: None,
                };
                self.return_to_rest();
            } else if selected == turn.from {
                self.return_to_rest();
            } else {
                self.clear_motion();
            }
        } else if self.current.as_deref().is_some_and(|old| old != selected) {
            self.clear_motion();
        }
        if self.current.as_deref() != Some(selected) {
            self.current = Some(selected.to_owned());
        }
        if let Some((now, motion)) = clock.zip(self.settle.as_mut()) {
            motion.aim(0., now);
            let (offset, more) = motion.advance(now);
            if more && offset.signum() == f64::from(self.pose.offset).signum() {
                self.pose.offset = offset as f32;
            } else {
                self.pose = PagePose::default();
                self.settle = None;
            }
        } else if clock.is_none() {
            self.pose = PagePose::default();
            self.settle = None;
        }
        AnimationUpdate {
            rebuild: prior != self.pose.offset || prior_neighbor != self.pose.neighbor.is_some(),
            request_next: self.settle.is_some(),
        }
    }

    fn return_to_rest(&mut self) {
        self.settle =
            (self.pose.offset != 0.).then(|| SpatialMotion::new(f64::from(self.pose.offset)));
    }

    fn clear_motion(&mut self) {
        self.gesture = None;
        self.pose = PagePose::default();
        self.settle = None;
    }
}

fn destination<'a>(
    tabs: impl IntoIterator<Item = (&'a str, bool)>,
    selected: &str,
    toward_next: bool,
) -> Option<&'a str> {
    let mut prior = None;
    let mut found = false;
    for (id, disabled) in tabs {
        if id == selected {
            if disabled {
                return None;
            }
            if !toward_next {
                return prior;
            }
            found = true;
        } else if !disabled {
            if found {
                return Some(id);
            }
            prior = Some(id);
        }
    }
    None
}

impl Theme {
    /// Mount one active tab panel and capture horizontal swipes inside its page.
    ///
    /// Use with a fixed Primary or Secondary tab bar. Keep this viewport in
    /// normal flow. The optional preview is paint-only and must use distinct
    /// IDs from the active page. The app can build it from the ID passed to
    /// `preview`. Nested captured controls keep their own drag binding.
    /// If the page needs vertical touch panning, add
    /// [`View::on_vertical_drag`] to the returned view and forward it to the
    /// page's vertical scroll owner. Wheel and keyboard input stay with the
    /// normal runtime routes.
    pub fn swipeable_tab_panel<M>(
        &self,
        options: SwipeableTabPanelOptions<'_>,
        swipe: &TabPageSwipe,
        content: View<M>,
        preview: impl FnOnce(&str) -> View<M>,
        on_input: impl Fn(TabPageSwipeInput) -> M + 'static,
    ) -> View<M> {
        let style = Style::column().width(Length::Percent(1.));
        let active = View::new(
            Node::new(Role::Group, "")
                .styled(style.clone())
                .slide_horizontally(swipe.offset()),
        )
        .children([content]);
        let neighbor = swipe.preview_tab().map(|id| {
            View::new(
                Node::new(Role::Group, "")
                    .styled(style.clone().absolute(Insets {
                        left: Length::Px(0.),
                        top: Length::Px(0.),
                        ..Insets::default()
                    }))
                    .slide_horizontally(swipe.offset() - swipe.offset().signum()),
            )
            .children([preview(id)])
            .without_interaction(None)
        });
        let viewport = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-page-viewport", options.tablist_id))
                .styled(style.clip(swipe.offset() != 0.)),
        )
        .children(std::iter::once(active).chain(neighbor));
        // The panel must stay a direct sibling of its TabList. Only its
        // content moves, so its accessible name, ID and focus do not move.
        self.tab_panel(
            options.id,
            options.tablist_id,
            options.tab_id,
            options.entry,
            viewport,
        )
        .restore_focus_in_subtree_on_removal(options.focus_fallback.unwrap_or(options.tab_id))
        .on_horizontal_drag_with_bounds(swipe.session.clone(), move |drag, bounds| {
            on_input(TabPageSwipeInput {
                drag,
                width: bounds.width,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use surface::{MicroDom, Node, Role};

    use super::*;

    const TABS: [(&str, bool); 4] = [
        ("first", false),
        ("paused", true),
        ("second", false),
        ("last", false),
    ];

    fn input(drag: HorizontalDrag) -> TabPageSwipeInput {
        TabPageSwipeInput { drag, width: 320. }
    }

    fn frame(dom: &MicroDom, now: f64, reduced_motion: bool) -> AnimationFrame<'_> {
        AnimationFrame {
            now_ms: Some(now),
            reduced_motion,
            dom,
            layout: None,
        }
    }

    #[test]
    fn preview_keeps_selection_and_release_skips_disabled_tabs() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut swipe = TabPageSwipe::default();
        let dir = LayoutDirection::LeftToRight;
        swipe.advance(&frame(&dom, 0., false), "first");
        let moving = input(HorizontalDrag::Move { delta_x: -96. });
        assert_eq!(swipe.apply(moving, "first", dir, TABS), None);
        assert_eq!(swipe.preview_tab(), Some("second"));
        assert_eq!(swipe.offset(), -0.3);
        let release = input(HorizontalDrag::End {
            delta_x: -96.,
            velocity_x: 0.,
        });
        assert_eq!(swipe.apply(release, "first", dir, TABS), Some("second"));
        assert_eq!(swipe.apply(release, "first", dir, TABS), None);
        let settling = swipe.advance(&frame(&dom, 10., false), "second");
        assert!(settling.rebuild && settling.request_next);
        assert_eq!(swipe.preview_tab(), None);
        assert_eq!(swipe.offset(), 0.7);
        swipe.advance(&frame(&dom, 300., false), "second");
        assert_eq!(swipe.offset(), 0.);
    }

    #[test]
    fn rtl_cancel_rejected_short_and_edge_drags_keep_the_same_page() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut swipe = TabPageSwipe::default();
        let dir = LayoutDirection::RightToLeft;
        swipe.advance(&frame(&dom, 0., false), "first");
        let previous = input(HorizontalDrag::Move { delta_x: -120. });
        swipe.apply(previous, "first", dir, TABS);
        assert_eq!(swipe.preview_tab(), None);
        let next = input(HorizontalDrag::Move { delta_x: 42. });
        swipe.apply(next, "first", dir, TABS);
        assert_eq!(swipe.preview_tab(), Some("second"));
        assert_eq!(
            swipe.apply(input(HorizontalDrag::Cancel), "first", dir, TABS),
            None
        );
        swipe.advance(&frame(&dom, 10., false), "first");
        swipe.advance(&frame(&dom, 300., false), "first");
        assert_eq!(swipe.offset(), 0.);
        let opposing_flick = input(HorizontalDrag::End {
            delta_x: 42.,
            velocity_x: -700.,
        });
        assert_eq!(swipe.apply(opposing_flick, "first", dir, TABS), None);
        let valid_flick = input(HorizontalDrag::End {
            delta_x: 42.,
            velocity_x: 700.,
        });
        assert_eq!(swipe.apply(valid_flick, "first", dir, TABS), Some("second"));
        swipe.advance(&frame(&dom, 320., false), "first");
        assert_eq!(swipe.offset(), 0.);
        assert_eq!(swipe.preview_tab(), None);
    }

    #[test]
    fn reduced_motion_keeps_the_gesture_but_has_no_travel() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut swipe = TabPageSwipe::default();
        let dir = LayoutDirection::RightToLeft;
        swipe.advance(&frame(&dom, 0., true), "second");
        let moving = input(HorizontalDrag::Move { delta_x: -104. });
        swipe.apply(moving, "second", dir, TABS);
        assert_eq!(swipe.preview_tab(), None);
        assert_eq!(swipe.offset(), 0.);
        let release = input(HorizontalDrag::End {
            delta_x: -104.,
            velocity_x: 0.,
        });
        assert_eq!(swipe.apply(release, "second", dir, TABS), Some("first"));
        let settled = swipe.advance(&frame(&dom, 12., true), "first");
        assert_eq!(swipe.offset(), 0.);
        assert!(!settled.request_next);
    }
}
