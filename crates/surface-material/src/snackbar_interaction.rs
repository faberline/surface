//! Hold detection and swipe to dismiss for a presented Snackbar.

use surface::{NodeId, PaintTransform, Rect};
use surface_app::{AnimationFrame, FrameInput, HorizontalDrag, HorizontalDragSession, View};

/// The same release thresholds as the navigation drawer.
const DISMISS_FRACTION: f32 = 0.5;
const FLING_VELOCITY: f32 = 400.;
/// Room for the level 3 shadow around the painted panel.
const SHADOW_MARGIN: f32 = 16.;

/// Whether the user holds the Snackbar with this ID: a mouse pointer is over
/// it, focus is on it or one of its controls, or a touch that started on it
/// is down. Pass the answer to
/// [`SnackbarQueue::set_paused`](crate::SnackbarQueue::set_paused).
pub fn snackbar_is_held(frame: &AnimationFrame<'_>, input: &FrameInput<'_>, id: &str) -> bool {
    let Some(root) = frame.dom.by_id(id) else {
        return false;
    };
    let within = |node: NodeId| {
        std::iter::successors(Some(node), |node| frame.dom.get(*node).ok()?.parent())
            .any(|node| node == root)
    };
    if input
        .focused
        .and_then(|focused| frame.dom.by_id(focused))
        .is_some_and(within)
    {
        return true;
    }
    let Some(node) = frame
        .layout
        .and_then(|layout| layout.nodes.get(root.index()))
    else {
        return false;
    };
    let visible = node.bounds.intersect(node.clip);
    input
        .pointer
        .into_iter()
        .chain(input.touch.map(|touch| touch.origin))
        .any(|(x, y)| visible.contains(x, y))
}

/// The horizontal swipe on one presented Snackbar. Keep one for each message.
#[derive(Default)]
pub struct SnackbarSwipe {
    session: HorizontalDragSession,
    offset: f32,
}

impl SnackbarSwipe {
    pub fn new() -> Self {
        Self::default()
    }

    /// The painted horizontal displacement in logical pixels.
    pub fn offset(&self) -> f32 {
        self.offset
    }

    /// Apply a drag on a panel of `width`. Returns true when the release
    /// dismisses. Then do what Close and the timeout do. The offset stays, so
    /// the outgoing paint leaves from where the finger left it.
    pub fn apply(&mut self, drag: HorizontalDrag, width: f32) -> bool {
        let finite = |value: f32| if value.is_finite() { value } else { 0. };
        match drag {
            HorizontalDrag::Move { delta_x } => {
                self.offset = finite(delta_x);
                false
            }
            HorizontalDrag::End {
                delta_x,
                velocity_x,
            } => {
                let delta = finite(delta_x);
                let fling = velocity_x.abs() >= FLING_VELOCITY && velocity_x * delta > 0.;
                let dismiss =
                    width > 0. && delta != 0. && (delta.abs() >= width * DISMISS_FRACTION || fling);
                self.offset = if dismiss { delta } else { 0. };
                dismiss
            }
            _ => {
                self.offset = 0.;
                false
            }
        }
    }

    /// Track horizontal drags on a Snackbar view and paint it at the offset.
    /// `on_drag` receives each drag and the panel width for [`Self::apply`].
    /// Layout and hit targets do not move.
    pub fn attach<M: 'static>(
        &self,
        snackbar: View<M>,
        on_drag: impl Fn(HorizontalDrag, f32) -> M + 'static,
    ) -> View<M> {
        let offset = self.offset;
        snackbar
            .on_horizontal_drag_with_bounds(self.session.clone(), move |drag, bounds| {
                on_drag(drag, bounds.width)
            })
            .paint_subtree_transform_with_bounds(move |bounds| {
                (offset != 0.).then(|| {
                    let source = Rect::new(
                        bounds.x - SHADOW_MARGIN,
                        bounds.y - SHADOW_MARGIN,
                        bounds.width + 2. * SHADOW_MARGIN,
                        bounds.height + 2. * SHADOW_MARGIN,
                    );
                    let destination =
                        Rect::new(source.x + offset, source.y, source.width, source.height);
                    PaintTransform {
                        source,
                        destination,
                        clip: destination,
                        radius: 0.,
                        opacity: 1.,
                    }
                })
            })
    }
}
