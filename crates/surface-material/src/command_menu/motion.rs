use std::{cell::Cell, rc::Rc};

use surface::{PaintTransform, Rect};
use surface_app::{AnimationFrame, AnimationUpdate, ToggleMotion, ToggleSpring};

/// Retain one Expressive menu panel's opening and closing motion.
///
/// Keep one instance per panel. Advance it with the same open state the
/// menu uses. Interaction follows that state immediately. An exiting panel
/// retains paint while `should_mount` returns true.
#[derive(Default)]
pub struct MenuPopupMotion {
    spring: ToggleMotion,
    pose: Rc<Cell<f32>>,
}

impl MenuPopupMotion {
    /// Start at rest. The default starts closed.
    pub fn new(open: bool) -> Self {
        Self {
            spring: ToggleMotion::new(open),
            pose: Rc::new(Cell::new(if open { 1. } else { 0. })),
        }
    }

    /// Current fraction from closed to fully visible.
    pub fn progress(&self) -> f32 {
        self.pose.get()
    }

    /// Keep paint until an already visible panel finishes closing.
    pub fn should_mount(&self, open: bool) -> bool {
        open || self.progress() > 0.
    }

    /// Preserve the current pose when a new target reverses motion.
    /// Reduced Motion and frames without a valid clock settle immediately.
    pub fn advance(&mut self, frame: &AnimationFrame<'_>, open: bool) -> AnimationUpdate {
        let was_visible = self.progress() > 0.;
        let immediate = frame.reduced_motion || (!open && !was_visible);
        let (progress, request_next) = self.spring.sample(
            open,
            frame.now_ms,
            immediate,
            ToggleSpring::StandardFastEffects,
        );
        self.pose.set(progress);
        AnimationUpdate {
            rebuild: !open && was_visible && progress == 0.,
            request_next,
        }
    }

    pub(super) fn painter(
        &self,
        panel: Rect,
        anchor: Rect,
        viewport: Rect,
    ) -> impl Fn() -> Option<PaintTransform> + 'static {
        let pose = self.pose.clone();
        let origin_x = (anchor.x + anchor.width / 2.).clamp(panel.x, panel.x + panel.width);
        let origin_y = (anchor.y + anchor.height / 2.).clamp(panel.y, panel.y + panel.height);
        move || {
            let progress = pose.get();
            if progress == 1. {
                return None;
            }
            // Use the full viewport as the source so the panel's elevation
            // shadow can travel with it. Only this panel's paint is transformed.
            let width = 0.8 + progress * 0.2;
            let height = 0.94 + progress * 0.06;
            Some(PaintTransform {
                source: viewport,
                destination: Rect::new(
                    origin_x + (viewport.x - origin_x) * width,
                    origin_y + (viewport.y - origin_y) * height,
                    viewport.width * width,
                    viewport.height * height,
                ),
                clip: viewport,
                radius: 0.,
                opacity: progress,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use surface::{MicroDom, Node, Role};

    use super::*;

    fn frame(dom: &MicroDom, now_ms: Option<f64>, reduced_motion: bool) -> AnimationFrame<'_> {
        AnimationFrame {
            now_ms,
            reduced_motion,
            dom,
            layout: None,
        }
    }

    #[test]
    fn menu_motion_reverses_from_the_visible_pose_and_retires() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut motion = MenuPopupMotion::default();
        assert!(!motion.should_mount(false));
        assert!(
            motion
                .advance(&frame(&dom, Some(10.), false), true)
                .request_next
        );
        let popup = Rect::new(120., 50., 160., 100.);
        let anchor = Rect::new(70., 56., 40., 48.);
        let viewport = Rect::new(0., 0., 320., 240.);
        let presenter = motion.painter(popup, anchor, viewport);
        let start = presenter().unwrap();
        assert!(start.is_valid());
        assert_eq!(start.opacity, 0.);
        assert!((start.destination.x + 120. * 0.8 - 120.).abs() < 0.001);
        motion.advance(&frame(&dom, Some(45.), false), true);
        let before_close = motion.progress();
        assert!((0. ..1.).contains(&before_close) && before_close > 0.);
        motion.advance(&frame(&dom, Some(45.), false), false);
        assert_eq!(motion.progress(), before_close);
        assert!(motion.should_mount(false));
        let settled = motion.advance(&frame(&dom, Some(1045.), false), false);
        assert!(settled.rebuild);
        assert!(!settled.request_next);
        assert!(!motion.should_mount(false));
    }

    #[test]
    fn reduced_motion_settles_the_menu_on_the_same_frame() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut motion = MenuPopupMotion::default();
        assert_eq!(
            motion.advance(&frame(&dom, Some(10.), true), true),
            AnimationUpdate::default(),
        );
        assert_eq!(motion.progress(), 1.);
        assert!(motion.advance(&frame(&dom, None, false), false).rebuild);
        assert!(!motion.should_mount(false));
    }
}
