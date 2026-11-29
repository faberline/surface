//! Retained paint for a decorative Material badge.

use std::{cell::Cell, rc::Rc};

use surface::{PaintTransform, Rect};
use surface_app::{AnimationFrame, AnimationUpdate, ToggleMotion, ToggleSpring};

use crate::BadgeContent;

/// Animate a decorative badge with Material Standard Fast Effects.
///
/// The application supplies the badge content each frame. It also supplies
/// the localized name of the badge owner. When the app clears a badge,
/// update that name at once. The old visual content remains while it fades.
pub struct BadgeMotion {
    track: ToggleMotion,
    opacity: Rc<Cell<f32>>,
    content: OwnedContent,
}

impl Default for BadgeMotion {
    fn default() -> Self {
        Self::new(BadgeContent::Hidden)
    }
}

impl BadgeMotion {
    /// Start at rest with the supplied content.
    pub fn new(content: BadgeContent<'_>) -> Self {
        let visible = content != BadgeContent::Hidden;
        Self {
            track: ToggleMotion::new(visible),
            opacity: Rc::new(Cell::new(if visible { 1. } else { 0. })),
            content: OwnedContent::from(content),
        }
    }

    /// Sample the desired content and request a redraw while it animates.
    ///
    /// Keep this state beside its owner across rebuilds. A hidden badge
    /// retains its last visual content until it becomes transparent. Reduce
    /// Motion settles the transition on the current frame.
    pub fn advance(
        &mut self,
        frame: &AnimationFrame<'_>,
        content: BadgeContent<'_>,
    ) -> AnimationUpdate {
        let visible = content != BadgeContent::Hidden;
        let snap = frame.reduced_motion || (!visible && self.opacity.get() == 0.);
        let (opacity, request_next) = self.track.sample(
            visible,
            frame.now_ms,
            snap,
            ToggleSpring::StandardFastEffects,
        );
        self.opacity.set(opacity);

        let rebuild = (visible || opacity == 0.) && content != self.content();
        if rebuild {
            self.content = OwnedContent::from(content);
        }
        AnimationUpdate {
            rebuild,
            request_next,
        }
    }

    /// The currently painted opacity.
    pub fn opacity(&self) -> f32 {
        self.opacity.get()
    }

    pub(crate) fn content(&self) -> BadgeContent<'_> {
        self.content.borrow()
    }

    pub(crate) fn painter(&self, viewport: Rect) -> impl Fn() -> Option<PaintTransform> + 'static {
        let opacity = self.opacity.clone();
        move || {
            let opacity = opacity.get();
            (opacity != 1.).then_some(PaintTransform {
                source: viewport,
                destination: viewport,
                clip: viewport,
                radius: 0.,
                opacity,
            })
        }
    }
}

enum OwnedContent {
    Hidden,
    Dot,
    Label(String),
    Count(u32),
}

impl OwnedContent {
    fn borrow(&self) -> BadgeContent<'_> {
        match self {
            Self::Hidden => BadgeContent::Hidden,
            Self::Dot => BadgeContent::Dot,
            Self::Label(text) => BadgeContent::Label(text),
            Self::Count(value) => BadgeContent::Count(*value),
        }
    }
}

impl From<BadgeContent<'_>> for OwnedContent {
    fn from(content: BadgeContent<'_>) -> Self {
        match content {
            BadgeContent::Hidden => Self::Hidden,
            BadgeContent::Dot => Self::Dot,
            BadgeContent::Label(text) => Self::Label(text.to_owned()),
            BadgeContent::Count(value) => Self::Count(value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use surface::{MicroDom, Node, Role};

    fn frame(dom: &MicroDom, time: f64, reduced_motion: bool) -> AnimationFrame<'_> {
        AnimationFrame {
            now_ms: Some(time),
            reduced_motion,
            dom,
            layout: None,
        }
    }

    #[test]
    fn fade_keeps_the_previous_content_and_reverses_at_the_current_opacity() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut motion = BadgeMotion::new(BadgeContent::Count(42));
        let viewport = Rect::new(0., 0., 320., 640.);
        let paint = motion.painter(viewport);
        assert!(paint().is_none());

        let fade = motion.advance(&frame(&dom, 10., false), BadgeContent::Hidden);
        assert!(!fade.rebuild && fade.request_next);
        let fade = motion.advance(&frame(&dom, 45., false), BadgeContent::Hidden);
        assert!(!fade.rebuild && fade.request_next);
        assert_eq!(motion.content(), BadgeContent::Count(42));
        let before = paint().unwrap();
        assert_eq!(before.source, viewport);
        assert_eq!(before.destination, viewport);
        assert!((0. ..1.).contains(&before.opacity));

        let reopen = motion.advance(&frame(&dom, 45., false), BadgeContent::Dot);
        assert!(reopen.rebuild && reopen.request_next);
        assert_eq!(motion.content(), BadgeContent::Dot);
        assert!((motion.opacity() - before.opacity).abs() < 1e-6);
        let settled = motion.advance(&frame(&dom, 800., false), BadgeContent::Dot);
        assert!(!settled.rebuild && !settled.request_next);
        assert!(paint().is_none());
    }

    #[test]
    fn reduced_motion_removes_the_retained_badge_immediately() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let mut motion = BadgeMotion::new(BadgeContent::Dot);
        motion.advance(&frame(&dom, 0., false), BadgeContent::Hidden);
        motion.advance(&frame(&dom, 35., false), BadgeContent::Hidden);
        let reduced = motion.advance(&frame(&dom, 35., true), BadgeContent::Hidden);
        assert!(reduced.rebuild && !reduced.request_next);
        assert_eq!(motion.content(), BadgeContent::Hidden);
        assert_eq!(motion.opacity(), 0.);
    }
}
