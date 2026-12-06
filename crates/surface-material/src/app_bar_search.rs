use surface::{Align, Insets, Length, Node, Rect, Role, Style, TextScaling};
use surface_app::{AnimationFrame, AnimationUpdate, CursorStyle, ToggleMotion, ToggleSpring, View};

use crate::{shape::LayoutDirection, typography, IconButtonKind, Theme};

/// Names and current input for a Search View opened from an app bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppBarSearchOptions<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub input_label: &'a str,
    pub close_label: &'a str,
    pub clear_label: &'a str,
    pub query: &'a str,
    pub direction: LayoutDirection,
}

/// Caller-controlled results and dismissal messages.
pub struct AppBarSearchContent<M> {
    pub results: View<M>,
    pub on_close: M,
    pub on_clear: M,
}

/// Retained transition for one caller-controlled app bar Search View.
#[derive(Default)]
pub struct AppBarSearchMotion {
    spring: ToggleMotion,
    progress: f32,
}

impl AppBarSearchMotion {
    /// Start at the requested resting state.
    pub fn new(open: bool) -> Self {
        Self {
            spring: ToggleMotion::new(open),
            progress: if open { 1. } else { 0. },
        }
    }

    /// Fraction from the measured Search entry to the full viewport.
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// Measure a fully visible Search entry in the last completed layout.
    pub fn measured_anchor(frame: &AnimationFrame<'_>, id: &str) -> Option<Rect> {
        let layout = frame.layout?;
        let node = layout.nodes.get(frame.dom.by_id(id)?.index())?;
        (fits(node.bounds, layout.viewport) && fits(node.bounds, node.clip)).then_some(node.bounds)
    }

    /// Advance the transition using the same geometry passed to the builder.
    /// Missing geometry, a missing clock, and Reduce Motion snap to the target.
    pub fn advance(
        &mut self,
        frame: &AnimationFrame<'_>,
        open: bool,
        anchor: Option<Rect>,
        viewport: Rect,
    ) -> AnimationUpdate {
        let (progress, request_next) = self.spring.sample(
            open,
            frame.now_ms,
            frame.reduced_motion || !anchor.is_some_and(|r| fits(r, viewport)),
            ToggleSpring::StandardDefaultSpatial,
        );
        let rebuild = self.progress != progress;
        self.progress = progress;
        AnimationUpdate {
            rebuild,
            request_next,
        }
    }

    /// Current finite container bounds, or the viewport when geometry is unavailable.
    pub fn container_bounds(&self, anchor: Option<Rect>, viewport: Rect) -> Rect {
        let Some(start) = anchor.filter(|r| fits(*r, viewport)) else {
            return viewport;
        };
        let p = self.progress;
        let lerp = |a: f32, b: f32| a + (b - a) * p;
        Rect::new(
            lerp(start.x, viewport.x),
            lerp(start.y, viewport.y),
            lerp(start.width, viewport.width),
            lerp(start.height, viewport.height),
        )
    }
}

fn fits(inner: Rect, outer: Rect) -> bool {
    fn valid(r: Rect) -> bool {
        r.width > 0.
            && r.height > 0.
            && [r.x, r.y, r.x + r.width, r.y + r.height]
                .into_iter()
                .all(f32::is_finite)
    }
    valid(inner)
        && valid(outer)
        && inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.width <= outer.x + outer.width
        && inner.y + inner.height <= outer.y + outer.height
}

/// Geometry and lifecycle for the opt-in Search View transition.
pub struct AppBarSearchTransition<'a> {
    pub open: bool,
    pub anchor: Option<Rect>,
    pub viewport: Rect,
    pub motion: &'a AppBarSearchMotion,
    /// Used if the previous focus target no longer exists.
    pub restore_focus_to: Option<&'a str>,
}

impl Theme {
    /// Open a full-viewport modal Search View. The caller owns open state,
    /// query and results. Render it as a sibling above the app bar or page.
    ///
    /// Initial focus is in the editable search field. Escape respects IME
    /// composition and then closes the view. Dismissal restores prior focus.
    /// The view reserves `{id}-view`, `{id}-layer`, `{id}-header`, `{id}-input`,
    /// `{id}-close`, `{id}-clear` and `{id}-results`.
    pub fn app_bar_search_view<M: Clone>(
        &self,
        options: AppBarSearchOptions<'_>,
        content: AppBarSearchContent<M>,
        on_query: impl Fn(String) -> M + 'static,
    ) -> View<M> {
        let on_close = content.on_close.clone();
        let id = options.id;
        let panel = self.app_bar_search_panel(options, content, on_query, None);
        let mut backdrop = Style::column()
            .fixed(Insets::all(0.))
            .background(self.colors.surface);
        backdrop.z_index = 1000;
        panel.modal_with_backdrop(
            Node::new(Role::Group, "")
                .id(format!("{id}-layer"))
                .styled(backdrop),
            on_close,
        )
    }

    /// Build a live modal while open and inert paint during its exit.
    /// Advance the retained motion before building each frame.
    pub fn app_bar_search_view_with_motion<M: Clone>(
        &self,
        options: AppBarSearchOptions<'_>,
        content: AppBarSearchContent<M>,
        on_query: impl Fn(String) -> M + 'static,
        transition: AppBarSearchTransition<'_>,
    ) -> Option<View<M>> {
        let valid = transition
            .anchor
            .is_some_and(|r| fits(r, transition.viewport));
        if !transition.open && (!valid || transition.motion.progress() == 0.) {
            return None;
        }
        let on_close = content.on_close.clone();
        let id = options.id;
        let bounds = transition
            .motion
            .container_bounds(transition.anchor, transition.viewport);
        let mut panel =
            self.app_bar_search_panel(options, content, on_query, valid.then_some(bounds));
        if let Some(fallback) = transition.restore_focus_to {
            panel = panel.modal_focus_fallback(fallback);
        }
        let mut backdrop = Style::column().fixed(Insets::all(0.));
        backdrop.z_index = 1000;
        let backdrop = Node::new(Role::Group, "")
            .id(format!("{id}-layer"))
            .styled(backdrop);
        Some(if transition.open {
            panel.modal_with_backdrop(backdrop, on_close)
        } else {
            panel.retiring_modal_with_backdrop(backdrop)
        })
    }

    fn app_bar_search_panel<M: Clone>(
        &self,
        options: AppBarSearchOptions<'_>,
        content: AppBarSearchContent<M>,
        on_query: impl Fn(String) -> M + 'static,
        bounds: Option<Rect>,
    ) -> View<M> {
        let AppBarSearchContent {
            results,
            on_close,
            on_clear,
        } = content;
        let id = options.id;
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let input = View::new(
            Node::new(Role::TextInput, options.input_label)
                .id(format!("{id}-input"))
                .text(options.query)
                .styled(
                    Style::column()
                        .width(Length::Px(0.))
                        .height(Length::Px(48.))
                        .grow(1.)
                        .with_text_style(typography::BODY_LARGE)
                        .foreground(self.colors.on_surface),
                ),
        )
        .on_input(on_query)
        .cursor(CursorStyle::Text);
        let mut editor_children = vec![input];
        if !options.query.is_empty() {
            let clear = self
                .icon_button_with_text_scaling(
                    &format!("{id}-clear"),
                    options.clear_label,
                    ("×", TextScaling::Fixed),
                    IconButtonKind::Standard,
                    None,
                    false,
                    on_clear,
                )
                .accessible_activation()
                .protect_composition_on_press()
                .restore_focus_on_removal(format!("{id}-input"));
            editor_children.push(clear);
        }
        let mut editor = Node::new(Role::Group, "").styled(
            Style::row()
                .width(Length::Px(0.))
                .grow(1.)
                .align(Align::Center),
        );
        if rtl {
            editor = editor.reverse_row();
        }
        let close = self
            .icon_button_with_text_scaling(
                &format!("{id}-close"),
                options.close_label,
                (if rtl { "→" } else { "←" }, TextScaling::Fixed),
                IconButtonKind::Standard,
                None,
                false,
                on_close.clone(),
            )
            .accessible_activation()
            .protect_composition_on_press();
        let mut header_style = Style::row()
            .align(Align::Center)
            .gap(8.)
            .padding(4.)
            .background(self.colors.surface_container_high);
        header_style.min_height = 64.;
        let mut header = Node::new(Role::Group, "")
            .id(format!("{id}-header"))
            .styled(header_style);
        // The field is the first Tab stop. Put the Close button on the
        // physical leading side without changing the semantic order.
        if !rtl {
            header = header.reverse_row();
        }
        let header =
            View::new(header).children([View::new(editor).children(editor_children), close]);
        let results = View::new(
            Node::new(Role::Group, "")
                .id(format!("{id}-results"))
                .styled(Style::column().height(Length::Px(0.)).grow(1.).clip(true)),
        )
        .children([results])
        .accessibility_scroll_pages();
        let mut panel_style = Style::column()
            .width(Length::Percent(1.))
            .height(Length::Percent(1.))
            .background(self.colors.surface);
        if let Some(bounds) = bounds {
            panel_style = Style::column()
                .width(Length::Px(bounds.width))
                .height(Length::Px(bounds.height))
                .fixed(Insets {
                    left: Length::Px(bounds.x),
                    top: Length::Px(bounds.y),
                    ..Insets::default()
                })
                .background(self.colors.surface)
                .clip(true);
        }
        View::new(
            Node::new(Role::Dialog, options.title)
                .id(format!("{id}-view"))
                .tab_index(-1)
                .styled(panel_style),
        )
        .children([header, self.divider(&format!("{id}-divider")), results])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use surface::MicroDom;

    #[test]
    fn motion_reverses_without_jumping_and_snaps_when_needed() {
        let dom = MicroDom::new(Node::new(Role::Window, ""));
        let frame = |now_ms, reduced_motion| AnimationFrame {
            now_ms,
            reduced_motion,
            dom: &dom,
            layout: None,
        };
        let viewport = Rect::new(0., 0., 320., 600.);
        let measured = Rect::new(0., 0., 320., 64.);
        let anchor = Some(measured);
        let mut motion = AppBarSearchMotion::new(false);
        assert_eq!(motion.container_bounds(anchor, viewport), measured);
        motion.advance(&frame(Some(0.), false), true, anchor, viewport);
        assert!(
            motion
                .advance(&frame(Some(60.), false), true, anchor, viewport)
                .request_next
        );
        let middle = motion.container_bounds(anchor, viewport);
        assert!(middle.height > 64. && middle.height < 600.);
        motion.advance(&frame(Some(60.), false), false, anchor, viewport);
        assert_eq!(motion.container_bounds(anchor, viewport), middle);
        assert!(
            !motion
                .advance(&frame(Some(70.), true), false, anchor, viewport)
                .request_next
        );
        assert_eq!(motion.progress(), 0.);
        assert!(
            !motion
                .advance(&frame(Some(80.), false), true, None, viewport)
                .request_next
        );
        assert_eq!(motion.progress(), 1.);
        assert_eq!(motion.container_bounds(anchor, viewport), viewport);
        assert!(!fits(Rect::new(f32::NAN, 0., 2., 2.), viewport));
    }
}
