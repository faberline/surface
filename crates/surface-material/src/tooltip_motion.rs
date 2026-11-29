use std::{cell::Cell, rc::Rc};

use surface::{PaintTransform, Rect};
use surface_app::{AnimationFrame, AnimationUpdate, ToggleMotion, ToggleSpring};

/// Reversible paint motion for a tooltip.
///
/// Keep the same instance while the tooltip opens and closes. The caller
/// keeps the view mounted until `should_mount` returns false. A closed view
/// paints only; it no longer takes input, focus or accessibility actions.
pub struct TooltipMotion {
    spatial: ToggleMotion,
    effects: ToggleMotion,
    scale: Rc<Cell<f32>>,
    opacity: Rc<Cell<f32>>,
}

impl Default for TooltipMotion {
    fn default() -> Self {
        Self::new(false)
    }
}

impl TooltipMotion {
    /// Start at rest in the requested state.
    pub fn new(open: bool) -> Self {
        Self {
            spatial: ToggleMotion::new(open),
            effects: ToggleMotion::new(open),
            scale: Rc::new(Cell::new(if open { 1. } else { 0.8 })),
            opacity: Rc::new(Cell::new(if open { 1. } else { 0. })),
        }
    }

    /// Keep live content while open and inert paint until a closing motion ends.
    pub fn should_mount(&self, open: bool) -> bool {
        open || self.opacity.get() > 0.
    }

    /// Advance the scale and opacity tracks. Reduced Motion and a missing
    /// clock settle to the target. A reversal starts from the current pose.
    pub fn advance(&mut self, frame: &AnimationFrame<'_>, open: bool) -> AnimationUpdate {
        let was_painted = self.opacity.get() > 0.;
        let snap = frame.reduced_motion || (!open && !was_painted);
        let (spatial, spatial_next) =
            self.spatial
                .sample(open, frame.now_ms, snap, ToggleSpring::StandardFastSpatial);
        let (opacity, effects_next) =
            self.effects
                .sample(open, frame.now_ms, snap, ToggleSpring::StandardFastEffects);
        self.scale.set(0.8 + spatial * 0.2);
        self.opacity.set(opacity);
        AnimationUpdate {
            rebuild: !open && was_painted && opacity == 0.,
            request_next: spatial_next || effects_next,
        }
    }

    /// Make a paint transform around the measured tooltip center.
    pub(super) fn painter(
        &self,
        bounds: Rect,
        clip: Rect,
    ) -> impl Fn() -> Option<PaintTransform> + 'static {
        let scale = self.scale.clone();
        let opacity = self.opacity.clone();
        move || {
            let scale = scale.get();
            let opacity = opacity.get();
            if scale == 1. && opacity == 1. {
                return None;
            }
            // Preserve the caret and the whole elevation shadow. The transform
            // scales this paint group around the tooltip's layout center.
            let center_x = bounds.x + bounds.width / 2.;
            let center_y = bounds.y + bounds.height / 2.;
            Some(PaintTransform {
                source: clip,
                destination: Rect::new(
                    center_x + (clip.x - center_x) * scale,
                    center_y + (clip.y - center_y) * scale,
                    clip.width * scale,
                    clip.height * scale,
                ),
                clip,
                radius: 0.,
                opacity,
            })
        }
    }

    /// Current scale, from 0.8 to 1.0.
    pub fn scale(&self) -> f32 {
        self.scale.get()
    }

    /// Current opacity, from zero to one.
    pub fn opacity(&self) -> f32 {
        self.opacity.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use surface::{MicroDom, Node, Role};

    fn frame(
        dom: &surface::MicroDom,
        now_ms: Option<f64>,
        reduced_motion: bool,
    ) -> AnimationFrame<'_> {
        AnimationFrame {
            now_ms,
            reduced_motion,
            dom,
            layout: None,
        }
    }

    #[test]
    fn enters_with_material_scale_and_effect_tracks_and_settles() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut motion = TooltipMotion::default();
        assert!(motion.should_mount(true));
        let start = motion.advance(&frame(&dom, Some(0.), false), true);
        assert!(start.request_next);
        assert_eq!(motion.scale(), 0.8);
        assert_eq!(motion.opacity(), 0.);
        let end = motion.advance(&frame(&dom, Some(1000.), false), true);
        assert!(!end.request_next);
        assert_eq!(motion.scale(), 1.);
        assert_eq!(motion.opacity(), 1.);
    }

    #[test]
    fn exit_is_reversible_and_reduced_motion_retires_without_a_frame() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut motion = TooltipMotion::new(true);
        let exit = motion.advance(&frame(&dom, Some(10.), false), false);
        assert!(exit.request_next);
        assert!(motion.should_mount(false));
        let mid = motion.advance(&frame(&dom, Some(24.), false), false);
        assert!(mid.request_next);
        let scale = motion.scale();
        let opacity = motion.opacity();
        let reverse = motion.advance(&frame(&dom, Some(24.), false), true);
        assert!(reverse.request_next);
        assert!((motion.scale() - scale).abs() < 1e-6);
        assert!((motion.opacity() - opacity).abs() < 1e-6);
        motion.advance(&frame(&dom, Some(124.), false), true);
        assert!(motion.scale() > scale);
        assert!(motion.opacity() > opacity);

        let close = motion.advance(&frame(&dom, Some(125.), true), false);
        assert!(close.rebuild);
        assert!(!close.request_next);
        assert!(!motion.should_mount(false));
        assert_eq!(motion.scale(), 0.8);
        assert_eq!(motion.opacity(), 0.);
    }

    #[test]
    fn painter_scales_about_center_and_clips_to_the_viewport() {
        let motion = TooltipMotion::new(false);
        let bounds = Rect::new(10., 20., 100., 40.);
        let clip = Rect::new(0., 0., 200., 160.);
        let transform = (motion.painter(bounds, clip))().unwrap();
        assert_eq!(transform.source, clip);
        let destination = transform.destination;
        assert!((destination.x - 12.).abs() < 1e-5);
        assert!((destination.y - 8.).abs() < 1e-5);
        assert_eq!((destination.width, destination.height), (160., 128.));
        assert!((TooltipMotion::new(true).painter(bounds, clip))().is_none());
        assert_eq!(transform.clip, clip);
        assert_eq!(transform.opacity, 0.);
        assert!(transform.is_valid());
    }
}
