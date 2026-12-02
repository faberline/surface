//! Controlled toolbar visibility motion.

use surface::{Insets, Length, Node, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, ToggleMotion, ToggleSpring, View};

use crate::{Theme, ToolbarContent, ToolbarOptions, ToolbarVisibility};

/// Physical edge through which the toolbar leaves its viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarSlideEdge {
    Top,
    Bottom,
    Left,
    Right,
}

/// Retained animation for a toolbar's controlled visible state.
pub struct ToolbarVisibilityMotion {
    motion: ToggleMotion,
    collapse_motion: ToggleMotion,
    expansion: f32,
    progress: f32,
    target: ToolbarVisibility,
    paint_visibility: ToolbarVisibility,
}

impl ToolbarVisibilityMotion {
    pub fn new(visibility: ToolbarVisibility) -> Self {
        let visible = visibility != ToolbarVisibility::Hidden;
        Self {
            motion: ToggleMotion::new(visible),
            collapse_motion: ToggleMotion::new(visibility != ToolbarVisibility::Collapsed),
            expansion: if visibility == ToolbarVisibility::Collapsed {
                0.
            } else {
                1.
            },
            progress: if visible { 1. } else { 0. },
            target: visibility,
            paint_visibility: visibility,
        }
    }

    /// The fraction of the measured toolbar shown by the visibility viewport.
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// Fraction of the optional expanded controls currently shown.
    pub fn expansion(&self) -> f32 {
        self.expansion
    }

    /// Advance using the application's frame callback. A missing clock and
    /// reduced motion settle immediately.
    pub fn advance(
        &mut self,
        frame: &AnimationFrame<'_>,
        visibility: ToolbarVisibility,
    ) -> AnimationUpdate {
        if visibility != self.target {
            if visibility != ToolbarVisibility::Hidden {
                self.paint_visibility = visibility;
            }
            self.target = visibility;
        }
        let visible = visibility != ToolbarVisibility::Hidden;
        let previous = self.progress;
        let (progress, request_next) = self.motion.sample(
            visible,
            frame.now_ms,
            frame.reduced_motion,
            ToggleSpring::StandardFastSpatial,
        );
        self.progress = progress.clamp(0., 1.);
        let old_expansion = self.expansion;
        let expanded = self.paint_visibility != ToolbarVisibility::Collapsed;
        let (expansion, collapse_next) = self.collapse_motion.sample(
            expanded,
            frame.now_ms,
            frame.reduced_motion,
            ToggleSpring::StandardFastSpatial,
        );
        self.expansion = expansion.clamp(0., 1.);
        AnimationUpdate {
            rebuild: previous != self.progress || old_expansion != self.expansion,
            request_next: request_next || collapse_next,
        }
    }
}

/// Last full size of the toolbar, retained while its viewport is clipped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolbarVisibilityMeasurement {
    size: Option<(f32, f32)>,
    surface_size: Option<(f32, f32)>,
    optional_sizes: [Vec<(f32, f32)>; 2],
}
impl ToolbarVisibilityMeasurement {
    pub fn size(&self) -> Option<(f32, f32)> {
        self.size
    }
    pub fn advance(&mut self, toolbar_id: &str, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        let previous = self.clone();
        if let Some(layout) = frame.layout {
            if let Some(bounds) = frame
                .dom
                .by_id(&format!("{toolbar_id}-layout"))
                .and_then(|id| layout.nodes.get(id.index()))
                .map(|n| n.bounds)
            {
                if bounds.width.is_finite()
                    && bounds.height.is_finite()
                    && bounds.width > 0.
                    && bounds.height > 0.
                {
                    self.size = Some((bounds.width, bounds.height));
                }
            }
        }
        if let Some(layout) = frame.layout {
            if let Some(bounds) = frame
                .dom
                .by_id(toolbar_id)
                .and_then(|id| layout.nodes.get(id.index()))
                .map(|n| n.bounds)
            {
                if bounds.width.is_finite()
                    && bounds.height.is_finite()
                    && bounds.width > 0.
                    && bounds.height > 0.
                {
                    self.surface_size = Some((bounds.width, bounds.height));
                }
            }
        }
        if let Some(layout) = frame.layout {
            for (group, label) in ["leading", "trailing"].into_iter().enumerate() {
                for index in 0.. {
                    let id = format!("{toolbar_id}-motion-{label}-{index}");
                    let Some(node) = frame.dom.by_id(&id) else {
                        break;
                    };
                    let Some(bounds) = layout.nodes.get(node.index()).map(|node| node.bounds)
                    else {
                        break;
                    };
                    if bounds.width > 0.
                        && bounds.height > 0.
                        && bounds.width.is_finite()
                        && bounds.height.is_finite()
                    {
                        if self.optional_sizes[group].len() <= index {
                            self.optional_sizes[group].resize(index + 1, (0., 0.));
                        }
                        self.optional_sizes[group][index] = (bounds.width, bounds.height);
                    }
                }
            }
        }
        let changed = previous != *self;
        AnimationUpdate {
            rebuild: changed,
            request_next: changed,
        }
    }
}

impl Theme {
    /// Wrap a toolbar in a measured, clipped visibility viewport. While the
    /// toolbar hides, its controls cannot receive input or accessibility focus.
    /// During collapse, the retained core or FAB stays interactive. Reserve
    /// `{id}-motion-leading-{index}` and `{id}-motion-trailing-{index}` for
    /// the optional action wrappers. Keep item order stable during motion.
    pub fn toolbar_with_visibility_motion<M>(
        &self,
        mut options: ToolbarOptions<'_>,
        content: ToolbarContent<M>,
        edge: ToolbarSlideEdge,
        motion: &ToolbarVisibilityMotion,
        measurement: &ToolbarVisibilityMeasurement,
    ) -> View<M> {
        let target = options.visibility;
        let fallback = options.restore_focus_to;
        let id = format!("{}-visibility", options.id);
        let vertical = matches!(edge, ToolbarSlideEdge::Top | ToolbarSlideEdge::Bottom);
        if target == ToolbarVisibility::Hidden && motion.progress() == 0. {
            return View::new(
                Node::new(Role::Group, "")
                    .id(id)
                    .styled(Style::column().width(Length::Px(0.)).height(Length::Px(0.))),
            );
        }
        options.visibility = if target == ToolbarVisibility::Hidden {
            motion.paint_visibility
        } else {
            target
        };
        let bar = if content.fab.is_some() && options.kind != crate::ToolbarKind::Docked {
            self.toolbar_with_animated_fab(
                options,
                content,
                motion.expansion,
                measurement.surface_size,
            )
        } else if options.kind != crate::ToolbarKind::Docked {
            self.toolbar_with_animated_items(
                options,
                content,
                motion.expansion,
                &measurement.optional_sizes,
            )
        } else {
            self.toolbar(options, content)
        };
        let fraction = motion.progress();
        let mut style = Style::column().clip(fraction < 1.);
        let mut inner = Style::column();
        if let Some((width, height)) = measurement.size.filter(|_| fraction < 1.) {
            if vertical {
                style.height = Length::Px(height * fraction);
                style.width = Length::Px(width);
                inner = inner.width(Length::Px(width)).absolute(Insets {
                    top: Length::Px(if edge == ToolbarSlideEdge::Top {
                        -height * (1. - fraction)
                    } else {
                        0.
                    }),
                    left: Length::Px(0.),
                    ..Insets::default()
                });
            } else {
                style.width = Length::Px(width * fraction);
                style.height = Length::Px(height);
                inner = inner.width(Length::Px(width)).absolute(Insets {
                    left: Length::Px(if edge == ToolbarSlideEdge::Left {
                        -width * (1. - fraction)
                    } else {
                        0.
                    }),
                    top: Length::Px(0.),
                    ..Insets::default()
                });
            }
        }
        if fraction == 0. {
            if measurement.size.is_some() {
                style.width = Length::Px(0.);
            }
            style.height = Length::Px(0.);
        }
        let view = View::new(Node::new(Role::Group, "").id(id).styled(style))
            .children([View::new(Node::new(Role::Group, "").styled(inner)).children([bar])])
            .observe_scroll_geometry();
        if target == ToolbarVisibility::Hidden || fraction < 1. {
            view.without_interaction(Some(fallback))
        } else {
            view
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use surface::MicroDom;

    #[test]
    fn visibility_reverses_and_reduced_motion_settles() {
        let dom = MicroDom::new(Node::new(Role::Group, ""));
        let frame = |now_ms, reduced_motion| AnimationFrame {
            now_ms,
            reduced_motion,
            dom: &dom,
            layout: None,
        };
        let mut motion = ToolbarVisibilityMotion::new(ToolbarVisibility::Expanded);
        motion.advance(&frame(Some(0.), false), ToolbarVisibility::Hidden);
        motion.advance(&frame(Some(50.), false), ToolbarVisibility::Hidden);
        let partial = motion.progress();
        assert!(partial > 0. && partial < 1.);
        motion.advance(&frame(Some(50.), false), ToolbarVisibility::Expanded);
        assert!((motion.progress() - partial).abs() < 0.001);
        motion.advance(&frame(Some(60.), true), ToolbarVisibility::Expanded);
        assert_eq!(motion.progress(), 1.);
        motion.advance(&frame(Some(61.), true), ToolbarVisibility::Hidden);
        assert_eq!(motion.progress(), 0.);
    }
}
