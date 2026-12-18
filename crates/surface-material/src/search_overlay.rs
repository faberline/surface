//! Controlled Material Search overlay. The caller owns the query and results.

use surface::{Align, Color, Corners, Insets, Length, Node, Rect, Role, Style, TextScaling};
use surface_app::{
    CursorStyle, DisplayContrast, FocusNavigation, Key, SystemContrastColors, TextAction, View,
};

use crate::{
    app_bar::{search_icon, SearchEntryTextLayout},
    motion::STATE_CHANGE,
    search_layout::{plan_search_layout, SearchLayout, SearchPresentation, SearchStyle},
    search_motion::{SearchOverlayMotion, SearchOverlayMotionTarget},
    shape::{self, LayoutDirection},
    typography, IconButtonKind, Theme,
};

const TOUCH_TARGET: f32 = 48.;
const EDITOR_TEXT_INSET: f32 = 4.;
const MIN_EDITOR_WIDTH: f32 = 24.;
const MIN_MOTION_BAR_WIDTH: f32 = MIN_EDITOR_WIDTH + 2. * (TOUCH_TARGET + EDITOR_TEXT_INSET) + 8.;

/// Properties of the collapsed [Theme::search_overlay_opener].
#[derive(Clone, Copy, Debug)]
pub struct SearchOpenerOptions<'a> {
    pub id: &'a str,
    /// Search label. The opener shows it as a hint when the query is empty
    /// and includes it with a retained query in the accessible name.
    pub label: &'a str,
    pub query: &'a str,
    /// Width of the resting allocation before the style applies its margins.
    pub allocation_width: f32,
    pub style: SearchStyle,
    pub direction: LayoutDirection,
    pub expanded: bool,
}

/// Accessible labels, state and geometry for [Theme::search_overlay].
#[derive(Clone, Copy, Debug)]
pub struct SearchOverlayOptions<'a> {
    /// Unique, stable prefix for the editor and overlay controls.
    pub id: &'a str,
    pub open: bool,
    pub title: &'a str,
    pub input_label: &'a str,
    /// Hint shown while the query is empty. Use the same localized words
    /// for `input_label` when the hint is the field's only label.
    pub placeholder: Option<&'a str>,
    pub results_label: &'a str,
    pub back_label: &'a str,
    pub clear_label: &'a str,
    pub query: &'a str,
    pub style: SearchStyle,
    pub direction: LayoutDirection,
    /// Safe area in window coordinates. Recompute it after a resize.
    pub viewport: Rect,
    /// The caller's stable resting bar allocation before margins. Leave it
    /// absent until measured, or when the overlay always fills the viewport.
    pub anchor: Option<Rect>,
    /// The preferred outer height when docked. `None` uses the available room.
    pub preferred_docked_height: Option<f32>,
    /// A fallback when the original focus target vanishes while Search is open.
    pub restore_focus_to: Option<&'a str>,
    /// Localized result count or empty-state announcement. Place any visible
    /// empty-state content in the results slot.
    pub results_status: Option<&'a str>,
}

impl SearchOverlayOptions<'_> {
    /// Snapshot current geometry and state before advancing a retained motion.
    pub fn motion_target(&self) -> SearchOverlayMotionTarget {
        let destination = self.layout();
        let resting_bar = self
            .anchor
            .and_then(|anchor| self.style.resting_bar_bounds(anchor))
            .filter(|bar| {
                bar.width >= MIN_MOTION_BAR_WIDTH
                    && bar.height >= TOUCH_TARGET
                    && bar.x >= self.viewport.x
                    && bar.y >= self.viewport.y
                    && bar.x + bar.width <= self.viewport.x + self.viewport.width
                    && bar.y + bar.height <= self.viewport.y + self.viewport.height
                    && destination.is_some_and(|destination| {
                        destination.bar.width >= MIN_MOTION_BAR_WIDTH
                            && destination.bar.height >= TOUCH_TARGET
                    })
            });
        SearchOverlayMotionTarget {
            open: self.open,
            style: self.style,
            resting_bar,
            destination,
        }
    }

    fn layout(&self) -> Option<SearchLayout> {
        plan_search_layout(
            self.viewport,
            self.anchor,
            self.style,
            self.direction,
            self.preferred_docked_height,
        )
    }
}

/// Caller-authored result views and search actions.
pub struct SearchOverlayContent<M> {
    /// A results or suggestions view with stable IDs for interactive children.
    /// It may contain a roving group for result arrow navigation.
    pub results: View<M>,
    /// Optional plain ArrowDown target from the input. Supply the first
    /// enabled result from the current filtered list. The message may mount
    /// or reveal the target before focus moves. It should not activate it.
    pub first_result: Option<FocusNavigation<M>>,
    pub on_submit: M,
    pub on_clear: M,
    pub on_close: M,
}

impl Theme {
    /// Build the collapsed Search bar that opens a caller-controlled overlay.
    /// Reserve its full allocation and pass that same rectangle as the
    /// overlay anchor. This trigger displays the query and does not edit it.
    pub fn search_overlay_opener<M>(
        &self,
        options: SearchOpenerOptions<'_>,
        on_open: M,
        contrast: DisplayContrast,
    ) -> View<M> {
        let height = self.density.scale_height(
            surface_material_tokens::components::search::BAR_HEIGHT,
            surface_material_tokens::components::search::MIN_VISUAL_HEIGHT,
        );
        const ICON_SIDE: f32 = 24.;
        const PADDING: f32 = 16.;
        const LABEL_GAP: f32 = 16.;
        const FOCUS_WIDTH: f32 = 3.;
        const FOCUS_OUTSET: f32 = FOCUS_WIDTH + 2.;
        let width = if options.allocation_width.is_finite() {
            options.allocation_width.max(1.)
        } else {
            1.
        };
        let allocation = Rect::new(0., 0., width, height);
        let bounds = options
            .style
            .resting_bar_bounds(allocation)
            .unwrap_or(allocation);
        let system = forced_colors(contrast).map(|colors| colors.button);
        let fill = system.map_or(self.colors.surface_container_high, |pair| pair.background);
        let icon_ink = system.map_or(self.colors.on_surface, |pair| pair.foreground);
        let focus_ink = system.map_or(self.colors.secondary, |pair| pair.foreground);
        let shown_text = if options.query.is_empty() {
            options.label
        } else {
            options.query
        };
        let name = if options.query.is_empty() {
            options.label.to_owned()
        } else {
            format!("{shown_text} ({})", options.label)
        };
        let label_ink = if options.query.is_empty() && system.is_none() {
            self.colors.on_surface_variant
        } else {
            icon_ink
        };
        let mut style = Style::row()
            .width(Length::Px(bounds.width))
            .height(Length::Px(height))
            .corners(shape::FULL)
            .align(Align::Center)
            .justify(Align::Start)
            .padding(PADDING)
            .background(fill)
            .state_layer(icon_ink)
            .transition(STATE_CHANGE);
        if system.is_some() {
            style = style.border(2., icon_ink);
        }
        let mut opener = Node::new(Role::Button, name)
            .id(options.id)
            .styled(style)
            .focus_color(Color::TRANSPARENT)
            .keyboard_focus_only()
            // Search bar spec: hover and focus 8%, press 10% (docs/stitch-md3/search.md).
            .state_layer_alphas(20, 20, 26)
            .press_ripple(None);
        if options.direction == LayoutDirection::RightToLeft {
            opener = opener.reverse_row();
        }
        let icon = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-icon", options.id))
                .styled(
                    Style::row()
                        .width(Length::Px(ICON_SIDE))
                        .height(Length::Px(ICON_SIDE)),
                )
                .fill_contour(
                    search_icon()
                        .contour_dp(ICON_SIDE, icon_ink)
                        .expect("valid Search icon"),
                ),
        )
        .without_interaction(None);
        let label_width = (bounds.width - 2. * PADDING - ICON_SIDE - LABEL_GAP).max(0.);
        let label_x = if options.direction == LayoutDirection::RightToLeft {
            PADDING
        } else {
            PADDING + ICON_SIDE + LABEL_GAP
        };
        let label_bounds = Rect::new(label_x, 0., label_width, height);
        let text = View::new(
            Node::new(Role::Text, "")
                .id(format!("{}-label", options.id))
                .text(shown_text.lines().next().unwrap_or(""))
                .styled(
                    Style::column()
                        .with_text_style(typography::BODY_LARGE)
                        .foreground(label_ink),
                ),
        );
        let label = View::new(
            Node::new(Role::Group, "")
                .text("")
                .measured_group(SearchEntryTextLayout::leading(options.direction))
                .styled(
                    placed(Style::column(), label_bounds, Rect::default())
                        .with_text_style(typography::BODY_LARGE)
                        .clip(true),
                ),
        )
        .children([text])
        .without_interaction(None);
        let focus_bounds = Rect::new(
            -FOCUS_OUTSET,
            -FOCUS_OUTSET,
            bounds.width + 2. * FOCUS_OUTSET,
            height + 2. * FOCUS_OUTSET,
        );
        let focus = View::new(
            Node::new(Role::Group, "")
                .styled(placed(Style::column(), focus_bounds, Rect::default()).corners(shape::FULL))
                .focus_outline_from_parent()
                .keyboard_focus_only()
                .focus_color(focus_ink)
                .focus_outline_width(FOCUS_WIDTH),
        )
        .without_interaction(None);
        View::new(opener)
            .children([icon, label, focus])
            .on_press(on_open)
            .disclosure_expanded(options.expanded)
            .suppress_repeated_activation()
            .accessible_activation()
            .cursor(CursorStyle::Pointer)
    }

    /// Render the controlled open Search overlay as a sibling of page content.
    ///
    /// Docked and Full-screen share `{id}-dialog`, `{id}-input`, and
    /// `{id}-results`. Keep these IDs and the authored query across resizes
    /// to retain editing state, focus, and scroll where the new viewport fits.
    /// The modal initially focuses the editor and returns focus on dismissal.
    ///
    /// Plain Enter in the editor sends `on_submit` after IME composition
    /// and moves focus to the results region while keeping the query visible.
    /// Clear sends `on_clear`. Back, unhandled Escape, and backdrop dismissal
    /// send `on_close`. Render the caller's new model on the next rebuild.
    pub fn search_overlay<M: Clone + 'static>(
        &self,
        options: SearchOverlayOptions<'_>,
        content: SearchOverlayContent<M>,
        on_query: impl Fn(String) -> M + 'static,
    ) -> Option<View<M>> {
        self.search_overlay_with_display_contrast(
            options,
            content,
            on_query,
            DisplayContrast::Normal,
        )
    }

    /// Build Search using resolved host system colors when forced colors are active.
    /// Caller-owned results and the resting trigger retain their own appearance.
    pub fn search_overlay_with_display_contrast<M: Clone + 'static>(
        &self,
        options: SearchOverlayOptions<'_>,
        content: SearchOverlayContent<M>,
        on_query: impl Fn(String) -> M + 'static,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        if !options.open {
            return None;
        }
        Some(self.search_overlay_at(
            options,
            content,
            on_query,
            options.layout()?,
            1.,
            forced_colors(contrast),
        ))
    }

    /// Build Search at the current frame of a retained motion. Advance motion
    /// with [SearchOverlayOptions::motion_target] from the same caller state.
    /// The live editor and scope remain while `open` is true. Setting `open`
    /// false immediately leaves only an inert closing shell, if visible.
    pub fn search_overlay_with_motion<M: Clone + 'static>(
        &self,
        options: SearchOverlayOptions<'_>,
        content: SearchOverlayContent<M>,
        on_query: impl Fn(String) -> M + 'static,
        motion: &SearchOverlayMotion,
    ) -> Option<View<M>> {
        self.search_overlay_with_motion_and_display_contrast(
            options,
            content,
            on_query,
            motion,
            DisplayContrast::Normal,
        )
    }

    /// Build retained Search motion using resolved host system colors.
    pub fn search_overlay_with_motion_and_display_contrast<M: Clone + 'static>(
        &self,
        options: SearchOverlayOptions<'_>,
        content: SearchOverlayContent<M>,
        on_query: impl Fn(String) -> M + 'static,
        motion: &SearchOverlayMotion,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        let forced = forced_colors(contrast);
        let target = options.motion_target();
        let destination = target.destination?;
        let progress = motion.progress();
        let Some(rest) = target.resting_bar else {
            return self.search_overlay_with_display_contrast(options, content, on_query, contrast);
        };
        let layout = destination.interpolate_from(rest, progress);
        if options.open {
            Some(self.search_overlay_at(options, content, on_query, layout, progress, forced))
        } else {
            (progress > 0.).then(|| self.closing_search(options, layout, progress, forced))
        }
    }

    fn search_overlay_at<M: Clone + 'static>(
        &self,
        options: SearchOverlayOptions<'_>,
        content: SearchOverlayContent<M>,
        on_query: impl Fn(String) -> M + 'static,
        layout: SearchLayout,
        progress: f32,
        forced: Option<SystemContrastColors>,
    ) -> View<M> {
        let SearchOverlayContent {
            results,
            first_result,
            on_submit,
            on_clear,
            on_close,
        } = content;
        let id = |suffix| format!("{}-{suffix}", options.id);
        let input_id = id("input");
        let dialog_id = id("dialog");
        let results_id = id("results");
        let status_id = id("status");
        let panel = Node::new(Role::Dialog, options.title)
            .id(&dialog_id)
            .tab_index(-1)
            .focus_color(Color::TRANSPARENT)
            .styled(panel_style(self, layout, options.style, progress, forced));

        let results_live = progress == 1. || layout.results_viewport.height >= TOUCH_TARGET;
        let first_result = first_result.filter(|_| results_live);
        let submit_target = if results_live && layout.results_viewport.height > 0. {
            results_id.clone()
        } else {
            dialog_id
        };
        let submit_navigation = FocusNavigation {
            target: submit_target,
            message: on_submit,
        };
        let editor_result = first_result.clone();
        let input = search_input(self, options, (layout, forced), &input_id, on_query)
            .on_text_input_key_navigation(move |press| {
                if press.text_action() == Some(TextAction::Submit) {
                    Some(submit_navigation.clone())
                } else if press.key == Key::ArrowDown {
                    editor_result.clone()
                } else {
                    None
                }
            });
        let bar = search_bar(
            self,
            options,
            (layout, forced),
            input,
            &input_id,
            on_clear,
            on_close.clone(),
        );
        let mut children = vec![bar];
        if let Some(divider) = layout.divider {
            children.push(View::new(
                Node::new(Role::Separator, "").id(id("divider")).styled(
                    placed(Style::column(), divider, layout.bounds)
                        .background(forced.map_or(self.colors.outline, |c| c.canvas.foreground)),
                ),
            ));
        }

        let results_node = Node::new(Role::Group, options.results_label)
            .id(results_id)
            .tab_index(-1)
            .focus_color(Color::TRANSPARENT)
            .styled(
                placed(
                    Style::column(),
                    layout.results_viewport,
                    layout.results_surface,
                )
                .clip(true),
            );
        let results_view = View::new(results_node)
            .on_key_focus_navigation(move |press| {
                (press.modifiers.is_empty() && matches!(press.key, Key::ArrowDown | Key::Tab))
                    .then(|| first_result.clone())
                    .flatten()
            })
            .children([results.restore_focus_in_subtree_on_removal(&input_id)])
            .accessibility_scroll_pages()
            .vertical_touch_scroll();
        let results_view = if results_live {
            results_view
        } else {
            results_view.without_interaction(Some(&input_id))
        };
        children.push(
            View::new(
                Node::new(Role::Group, "")
                    .id(id("results-surface"))
                    .styled(results_style(self, layout, options.style, forced)),
            )
            .children([results_view]),
        );
        if let Some(status) = options.results_status {
            // Keep announcements projected if the results are scrolled away.
            children.push(View::new(
                Node::new(Role::Status, status).id(status_id).styled(placed(
                    Style::column(),
                    Rect::new(layout.bounds.x, layout.bounds.y, 1., 1.),
                    layout.bounds,
                )),
            ));
        }

        let mut panel = View::new(panel)
            .children(children)
            .modal_initial_focus(input_id);
        if let Some(target) = options.restore_focus_to {
            panel = panel.modal_focus_fallback(target);
        }
        panel.modal_with_backdrop(
            backdrop(self, id("layer"), layout.presentation, progress),
            on_close,
        )
    }

    fn closing_search<M>(
        &self,
        options: SearchOverlayOptions<'_>,
        layout: SearchLayout,
        progress: f32,
        forced: Option<SystemContrastColors>,
    ) -> View<M> {
        let id = |suffix| format!("{}-closing-{suffix}", options.id);
        let bar = bar_style(self, layout, options.style, forced);
        let mut children = vec![View::new(
            Node::new(Role::Group, "").id(id("bar")).styled(bar),
        )];
        if let Some(divider) = layout.divider {
            children.push(View::new(
                Node::new(Role::Group, "").id(id("divider")).styled(
                    placed(Style::column(), divider, layout.bounds)
                        .background(forced.map_or(self.colors.outline, |c| c.canvas.foreground)),
                ),
            ));
        }
        children.push(View::new(
            Node::new(Role::Group, "")
                .id(id("results-surface"))
                .styled(results_style(self, layout, options.style, forced)),
        ));
        let panel = View::new(
            Node::new(Role::Group, "")
                .id(id("shell"))
                .styled(panel_style(self, layout, options.style, progress, forced)),
        )
        .children(children);
        View::new(backdrop(self, id("layer"), layout.presentation, progress))
            .children([panel])
            .visual_overlay()
    }
}

fn backdrop(theme: &Theme, id: String, presentation: SearchPresentation, progress: f32) -> Node {
    let mut style = Style::column().fixed(Insets::all(0.));
    if presentation == SearchPresentation::Docked {
        let Color(red, green, blue, _) = theme.colors.scrim;
        style = style.background(Color(red, green, blue, (82. * progress).round() as u8));
    }
    style.z_index = 1000;
    Node::new(Role::Group, "").id(id).styled(style)
}

fn panel_style(
    theme: &Theme,
    layout: SearchLayout,
    style: SearchStyle,
    progress: f32,
    forced: Option<SystemContrastColors>,
) -> Style {
    let docked = layout.presentation == SearchPresentation::Docked;
    let color = match (docked, style) {
        (_, SearchStyle::Divided) => theme.colors.surface_container_high,
        (true, SearchStyle::Contained) => Color::TRANSPARENT,
        (false, SearchStyle::Contained) => theme.colors.surface_container_low,
    };
    let mut panel = placed(Style::column(), layout.bounds, Rect::default()).background(color);
    if let Some(c) = forced.filter(|_| !(docked && style == SearchStyle::Contained)) {
        panel = panel
            .background(c.canvas.background)
            .border(2., c.canvas.foreground);
    }
    if docked && style == SearchStyle::Divided {
        panel.corners(shape::EXTRA_LARGE)
    } else if !docked && progress < 1. {
        panel.corners(Corners::all(28. * (1. - progress)))
    } else {
        panel
    }
}

fn results_style(
    theme: &Theme,
    layout: SearchLayout,
    style: SearchStyle,
    forced: Option<SystemContrastColors>,
) -> Style {
    let results = placed(Style::column(), layout.results_surface, layout.bounds);
    let results =
        if layout.presentation == SearchPresentation::Docked && style == SearchStyle::Contained {
            results
                .background(theme.colors.surface_container_high)
                .corners(shape::MEDIUM)
        } else {
            results
        };
    if let Some(c) = forced {
        results
            .background(c.canvas.background)
            .border(2., c.canvas.foreground)
    } else {
        results
    }
}

fn bar_style(
    theme: &Theme,
    layout: SearchLayout,
    style: SearchStyle,
    forced: Option<SystemContrastColors>,
) -> Style {
    let bar = placed(Style::column(), layout.bar, layout.bounds);
    if let Some(c) = forced {
        let field = c.field.unwrap_or(c.canvas);
        return bar
            .background(field.background)
            .border(2., field.foreground)
            .corners(if style == SearchStyle::Contained {
                shape::FULL
            } else {
                shape::EXTRA_SMALL
            });
    }
    if style == SearchStyle::Contained {
        bar.background(theme.colors.surface_container_high)
            .corners(shape::FULL)
    } else {
        bar
    }
}

fn search_input<M: Clone + 'static>(
    theme: &Theme,
    options: SearchOverlayOptions<'_>,
    presentation: (SearchLayout, Option<SystemContrastColors>),
    input_id: &str,
    on_query: impl Fn(String) -> M + 'static,
) -> View<M> {
    let (layout, forced) = presentation;
    let ink = forced.map_or(theme.colors.on_surface, |c| {
        c.field.unwrap_or(c.canvas).foreground
    });
    let input = Node::new(Role::TextInput, options.input_label)
        .id(input_id)
        .text(options.query)
        .styled(
            Style::column()
                .width(Length::Px(0.))
                .height(Length::Px(TOUCH_TARGET.min(layout.controls.height)))
                .grow(1.)
                .corners(match options.style {
                    SearchStyle::Contained => shape::FULL,
                    SearchStyle::Divided => shape::EXTRA_SMALL,
                })
                .with_text_style(typography::BODY_LARGE)
                .foreground(ink),
        );
    let input = if let Some(c) = forced {
        input.focus_color(c.field.unwrap_or(c.canvas).foreground)
    } else {
        input
    };
    let input = View::new(input)
        .on_input(on_query)
        .center_single_line_text()
        .inset_single_line_text_horizontally(EDITOR_TEXT_INSET)
        .cursor(CursorStyle::Text);
    let input = if options.direction == LayoutDirection::RightToLeft {
        input.right_align_single_line_text()
    } else {
        input
    };
    if let Some(hint) = options.placeholder {
        input.text_input_placeholder(
            hint,
            forced.map_or(theme.colors.on_surface_variant, |c| {
                c.field.unwrap_or(c.canvas).foreground
            }),
        )
    } else {
        input
    }
}

fn search_bar<M>(
    theme: &Theme,
    options: SearchOverlayOptions<'_>,
    presentation: (SearchLayout, Option<SystemContrastColors>),
    input: View<M>,
    input_id: &str,
    on_clear: M,
    on_close: M,
) -> View<M> {
    let (layout, forced) = presentation;
    let rtl = options.direction == LayoutDirection::RightToLeft;
    let id = |suffix| format!("{}-{suffix}", options.id);
    let mut controls = Vec::new();
    let room_for_buttons = layout.controls.width - MIN_EDITOR_WIDTH;
    if layout.controls.height >= TOUCH_TARGET
        && room_for_buttons >= TOUCH_TARGET + EDITOR_TEXT_INSET
    {
        controls.push(search_button(
            theme,
            &id("back"),
            options.back_label,
            if rtl { "→" } else { "←" },
            on_close,
            forced,
        ));
    }
    controls.push(input);
    if !options.query.is_empty()
        && layout.controls.height >= TOUCH_TARGET
        && room_for_buttons >= 2. * (TOUCH_TARGET + EDITOR_TEXT_INSET)
    {
        controls.push(
            search_button(
                theme,
                &id("clear"),
                options.clear_label,
                "×",
                on_clear,
                forced,
            )
            .restore_focus_on_removal(input_id),
        );
    }
    let controls_style = placed(
        Style::row().align(Align::Center),
        layout.controls,
        layout.bar,
    );
    let controls_node = Node::new(Role::Group, "").styled(controls_style);
    let controls_node = if rtl {
        controls_node.reverse_row()
    } else {
        controls_node
    };
    let bar = bar_style(theme, layout, options.style, forced);
    View::new(Node::new(Role::Group, "").id(id("bar")).styled(bar))
        .children([View::new(controls_node).children(controls)])
}

fn search_button<M>(
    theme: &Theme,
    id: &str,
    label: &str,
    icon: &str,
    message: M,
    forced: Option<SystemContrastColors>,
) -> View<M> {
    if let Some(c) = forced {
        let face = View::new(
            Node::new(Role::Group, "").styled(
                Style::row()
                    .width(Length::Px(40.))
                    .height(Length::Px(40.))
                    .align(Align::Center)
                    .justify(Align::Center)
                    .corners(shape::FULL)
                    .background(c.button.background)
                    .border(2., c.button.foreground)
                    .state_layer(c.button.foreground),
            ),
        )
        .children([View::new(
            Node::new(Role::Text, icon)
                .text(icon)
                .text_scaling(TextScaling::Fixed)
                .styled(
                    Style::default()
                        .font_size(24.)
                        .foreground(c.button.foreground),
                ),
        )]);
        return View::new(
            Node::new(Role::Button, label)
                .id(id)
                .focus_color(c.field.unwrap_or(c.canvas).foreground)
                .styled(
                    Style::row()
                        .width(Length::Px(48.))
                        .height(Length::Px(48.))
                        .align(Align::Center)
                        .justify(Align::Center)
                        .corners(shape::FULL),
                ),
        )
        .children([face])
        .on_press(message)
        .cursor(CursorStyle::Pointer)
        .accessible_activation()
        .suppress_repeated_activation()
        .protect_composition_on_press();
    }
    theme
        .icon_button_with_text_scaling(
            id,
            label,
            (icon, TextScaling::Fixed),
            IconButtonKind::Standard,
            None,
            false,
            message,
        )
        .accessible_activation()
        .suppress_repeated_activation()
        .protect_composition_on_press()
}

fn placed(style: Style, rect: Rect, parent: Rect) -> Style {
    style
        .width(Length::Px(rect.width))
        .height(Length::Px(rect.height))
        .absolute(Insets {
            left: Length::Px(rect.x - parent.x),
            top: Length::Px(rect.y - parent.y),
            ..Insets::default()
        })
}

fn forced_colors(contrast: DisplayContrast) -> Option<SystemContrastColors> {
    if let DisplayContrast::Forced(colors) = contrast {
        Some(colors)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use surface::{PaintOp, TextMeasurer};
    use surface_app::{Application, Event, Runtime, SystemColorPair};

    #[derive(Clone)]
    enum Message {
        Open,
        Close,
        Other,
    }
    struct Demo {
        open: bool,
        forced: bool,
        motion: bool,
        field: bool,
        width: f32,
    }
    impl Application for Demo {
        type Message = Message;
        fn update(&mut self, msg: Message) {
            match msg {
                Message::Open => self.open = true,
                Message::Close => self.open = false,
                Message::Other => {}
            }
        }
        fn viewport_changed(&mut self, width: f32, _: f32) -> bool {
            self.width = width;
            true
        }
        fn view(&self) -> View<Message> {
            let theme = Theme::light();
            let options = SearchOverlayOptions {
                id: "search",
                open: self.open,
                title: "Search",
                input_label: "Query",
                placeholder: Some("Hint"),
                results_label: "Results",
                back_label: "Back",
                clear_label: "Clear",
                query: "query",
                style: SearchStyle::Contained,
                direction: LayoutDirection::RightToLeft,
                viewport: Rect::new(0., 0., self.width, 720.),
                anchor: Some(Rect::new(20., 20., 260., 56.)),
                preferred_docked_height: Some(300.),
                restore_focus_to: None,
                results_status: None,
            };
            let content = SearchOverlayContent {
                results: View::new(
                    Node::new(Role::Text, "Result")
                        .id("caller-result")
                        .text("Result")
                        .styled(Style::column().foreground(Color::rgb(111, 112, 113))),
                ),
                first_result: None,
                on_submit: Message::Other,
                on_clear: Message::Other,
                on_close: Message::Close,
            };
            let contrast = if self.forced {
                DisplayContrast::Forced(palette(self.field))
            } else {
                DisplayContrast::Normal
            };
            let overlay = if self.motion {
                theme.search_overlay_with_motion_and_display_contrast(
                    options,
                    content,
                    |_| Message::Other,
                    &SearchOverlayMotion::new(true),
                    contrast,
                )
            } else {
                theme.search_overlay_with_display_contrast(
                    options,
                    content,
                    |_| Message::Other,
                    contrast,
                )
            };
            View::new(Node::new(Role::Window, "Window").styled(Style::column())).children(
                std::iter::once(theme.button("trigger", "Open", Message::Open)).chain(overlay),
            )
        }
    }
    struct Metrics;
    impl TextMeasurer for Metrics {
        fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
            (text.chars().count() as f32 * size * 0.55, size * 1.2)
        }
    }
    fn palette(field: bool) -> SystemContrastColors {
        let pair = |n| SystemColorPair {
            background: Color::rgb(n, 0, 0),
            foreground: Color::rgb(0, n, 0),
        };
        let c = SystemContrastColors::new(pair(20), pair(40), pair(60))
            .with_disabled_text(Color::rgb(0, 0, 80));
        if field {
            c.with_field(pair(100))
        } else {
            c
        }
    }
    fn render(rt: &mut Runtime<Demo>, width: f32) {
        rt.render(width, 720., &mut Metrics).unwrap();
    }
    fn node<'a>(rt: &'a Runtime<Demo>, id: &str) -> &'a Node {
        rt.dom().get(rt.dom().by_id(id).unwrap()).unwrap()
    }
    fn bounds(rt: &Runtime<Demo>, id: &str) -> Rect {
        rt.computed().unwrap().nodes[rt.dom().by_id(id).unwrap().index()].bounds
    }

    #[test]
    fn forced_system_pairs_cover_bar_panel_buttons_and_keep_caller_content() {
        for (width, motion, has_field) in [(320., false, true), (960., true, false)] {
            let c = palette(has_field);
            let mut rt = Runtime::new(Demo {
                open: false,
                forced: true,
                motion,
                field: has_field,
                width,
            })
            .unwrap();
            render(&mut rt, width);
            assert!(rt.activate("trigger").unwrap());
            render(&mut rt, width);
            let field = c.field.unwrap_or(c.canvas);
            assert_eq!(
                node(&rt, "search-dialog").style().background,
                c.canvas.background
            );
            assert_eq!(
                node(&rt, "search-dialog").style().border_color,
                c.canvas.foreground
            );
            assert_eq!(
                node(&rt, "search-results-surface").style().background,
                c.canvas.background
            );
            assert_eq!(node(&rt, "search-bar").style().background, field.background);
            assert_eq!(
                node(&rt, "search-bar").style().border_color,
                field.foreground
            );
            assert_eq!(
                node(&rt, "search-input").style().foreground,
                field.foreground
            );
            for id in ["search-back", "search-clear"] {
                let button = rt.dom().by_id(id).unwrap();
                let face = rt.dom().children(button).next().unwrap();
                let face_node = rt.dom().get(face).unwrap();
                assert_eq!(face_node.style().background, c.button.background);
                assert_eq!(face_node.style().border_color, c.button.foreground);
                let icon = rt.dom().children(face).next().unwrap();
                assert_eq!(
                    rt.dom().get(icon).unwrap().style().foreground,
                    c.button.foreground
                );
            }
            assert_eq!(
                node(&rt, "caller-result").style().foreground,
                Color::rgb(111, 112, 113)
            );
            assert_eq!(rt.focused(), Some("search-input"));
            rt.dispatch(Event::Cancel).unwrap();
            assert!(!rt.app().open);
            assert_eq!(rt.focused(), Some("trigger"));
        }
    }
    #[test]
    fn forced_colors_keep_geometry_and_normal_palette() {
        for width in [320., 960.] {
            let mut normal = Runtime::new(Demo {
                open: true,
                forced: false,
                motion: false,
                field: true,
                width,
            })
            .unwrap();
            let mut forced = Runtime::new(Demo {
                open: true,
                forced: true,
                motion: false,
                field: true,
                width,
            })
            .unwrap();
            render(&mut normal, width);
            render(&mut forced, width);
            for id in [
                "search-dialog",
                "search-bar",
                "search-input",
                "search-back",
                "search-clear",
                "search-results",
            ] {
                assert_eq!(bounds(&normal, id), bounds(&forced, id), "{id}");
            }
            assert_eq!(
                node(&normal, "search-bar").style().background,
                Theme::light().colors.surface_container_high
            );
            let paint = forced.render(width, 720., &mut Metrics).unwrap();
            assert!(paint.ops.iter().any(|op| matches!(op, PaintOp::Stroke { color, .. } | PaintOp::ShapeStroke { color, .. } if *color == palette(true).canvas.foreground)));
        }
    }
    struct TouchDemo {
        open: bool,
        picks: usize,
    }
    impl Application for TouchDemo {
        type Message = Message;
        fn update(&mut self, message: Message) {
            match message {
                Message::Open => self.open = true,
                Message::Close => self.open = false,
                Message::Other => self.picks += 1,
            }
        }
        fn view(&self) -> View<Message> {
            let theme = Theme::light();
            let rows = View::new(Node::new(Role::Group, "").styled(Style::column())).children(
                (0..12).map(|i| {
                    View::new(
                        Node::new(Role::Button, "Result")
                            .id(format!("result-{i}"))
                            .styled(Style::column().height(Length::Px(48.))),
                    )
                    .on_press(Message::Other)
                    .accessible_activation()
                }),
            );
            let options = SearchOverlayOptions {
                id: "touch-search",
                open: self.open,
                title: "Search",
                input_label: "Query",
                placeholder: None,
                results_label: "Results",
                back_label: "Back",
                clear_label: "Clear",
                query: "",
                style: SearchStyle::Contained,
                direction: LayoutDirection::LeftToRight,
                viewport: Rect::new(0., 0., 320., 400.),
                anchor: None,
                preferred_docked_height: None,
                restore_focus_to: None,
                results_status: Some("12 results"),
            };
            let content = SearchOverlayContent {
                results: rows,
                first_result: None,
                on_submit: Message::Other,
                on_clear: Message::Other,
                on_close: Message::Close,
            };
            let overlay = theme.search_overlay(options, content, |_| Message::Other);
            View::new(Node::new(Role::Window, "Window").styled(Style::column())).children(
                std::iter::once(theme.button("touch-trigger", "Open", Message::Open))
                    .chain(overlay),
            )
        }
    }
    #[test]
    fn search_results_touch_drag_scrolls_without_activating_and_keeps_editor_pinned() {
        let mut rt = Runtime::new(TouchDemo {
            open: false,
            picks: 0,
        })
        .unwrap();
        rt.render(320., 400., &mut Metrics).unwrap();
        assert!(rt.activate("touch-trigger").unwrap());
        rt.render(320., 400., &mut Metrics).unwrap();
        let before =
            rt.computed().unwrap().nodes[rt.dom().by_id("result-1").unwrap().index()].bounds;
        let bar = rt.computed().unwrap().nodes[rt.dom().by_id("touch-search-bar").unwrap().index()]
            .bounds;
        let (x, y) = (before.x + 40., before.y + 25.);
        rt.dispatch_touch(Event::PointerDown { x, y }).unwrap();
        assert!(rt.has_touch_scroll_capture());
        rt.dispatch_touch(Event::PointerMove { x, y: y - 32. })
            .unwrap();
        rt.dispatch_touch(Event::PointerUp { x, y: y - 32. })
            .unwrap();
        rt.render(320., 400., &mut Metrics).unwrap();
        let after =
            rt.computed().unwrap().nodes[rt.dom().by_id("result-1").unwrap().index()].bounds;
        assert_eq!(after.y, before.y - 32.);
        assert_eq!(
            rt.computed().unwrap().nodes[rt.dom().by_id("touch-search-bar").unwrap().index()]
                .bounds,
            bar
        );
        assert_eq!(rt.focused(), Some("touch-search-input"));
        assert_eq!(rt.app().picks, 0);
    }
}
