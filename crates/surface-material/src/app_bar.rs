//! Material 3 app bars for titles, navigation, actions and entry to Search.

use surface::{
    Align, Insets, Length, MeasuredGroupLayout, Node, Rect, Role, Style, TextAlignment,
    TextMeasurer, TextScaling, TextStyle,
};
use surface_app::{AnimationFrame, AnimationUpdate, CursorStyle, DisplayContrast, View};

use crate::{
    motion::STATE_CHANGE, shape, shape::LayoutDirection, typography, vector_icon::VectorIconSize,
    IconButtonKind, Theme, VectorIcon,
};

const SMALL_HEIGHT: f32 = 64.;
const CONTROL_SIZE: f32 = 48.;
const EDGE_SPACE: f32 = 4.;
const SEARCH_LANE_GAP: f32 = 8.;
const SEARCH_HEIGHT: f32 = 56.;
const SEARCH_FULL_WIDTH_LIMIT: f32 = 312.;
const SEARCH_ICON: f32 = 24.;
const SEARCH_PADDING: f32 = 12.;
const SEARCH_FOCUS_OUTSET: f32 = 5.;

/// The kind of app bar at the top of a page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppBarKind {
    #[default]
    Small,
    CenterAligned,
    MediumFlexible,
    LargeFlexible,
    Search,
}

/// Horizontal alignment of the title and subtitle, or Search entry text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppBarTitleAlignment {
    #[default]
    Start,
    Center,
}

impl AppBarKind {
    /// The difference between the nominal expanded and collapsed heights.
    /// A bar may grow beyond the nominal heights when its content needs room.
    pub fn collapse_distance(self, has_subtitle: bool) -> f32 {
        match (self, has_subtitle) {
            (Self::MediumFlexible, false) => 112. - SMALL_HEIGHT,
            (Self::MediumFlexible, true) => 136. - SMALL_HEIGHT,
            (Self::LargeFlexible, false) => 120. - SMALL_HEIGHT,
            (Self::LargeFlexible, true) => 152. - SMALL_HEIGHT,
            _ => 0.,
        }
    }

    fn flexible(self) -> bool {
        matches!(self, Self::MediumFlexible | Self::LargeFlexible)
    }
}

/// Localized names, layout and caller-controlled scroll appearance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppBarOptions<'a> {
    pub id: &'a str,
    /// Page title, or the group name for the Search kind.
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub kind: AppBarKind,
    pub direction: LayoutDirection,
    /// 0 is expanded and 1 is collapsed. Only flexible bars use this value.
    pub collapse: f32,
    /// The main content is scrolled under this bar.
    pub scrolled: bool,
}

impl AppBarOptions<'_> {
    pub fn collapse_distance(self) -> f32 {
        self.kind.collapse_distance(self.subtitle.is_some())
    }
}

/// Leading control, trailing controls and optional Search entry.
///
/// Supply actions in logical order. Use compact controls in the aligned
/// top row, and place additional actions in an overflow menu as needed.
pub struct AppBarContent<M> {
    pub leading: Option<View<M>>,
    pub actions: Vec<View<M>>,
    /// The Search kind displays this view in place of the visual title.
    pub search: Option<View<M>>,
}

/// Labels and colors for an adaptive app bar Search entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppBarSearchEntryOptions<'a> {
    pub id: &'a str,
    /// The full accessible name.
    pub label: &'a str,
    /// A short visible label that fits at the application's narrowest width.
    pub visible_label: &'a str,
    pub direction: LayoutDirection,
    pub alignment: AppBarTitleAlignment,
    pub scrolled: bool,
}

/// Caller-controlled visibility. One is fully visible; zero is hidden.
#[derive(Clone, Copy, Debug)]
pub struct AppBarVisibility<'a> {
    pub fraction: f32,
    /// Focus destination when the focused bar control becomes hidden.
    pub focus_fallback: Option<&'a str>,
}

/// Retained measurement of the bar's full, unclipped layout height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AppBarVisibilityMeasurement {
    height: Option<f32>,
    first_target_top: Option<f32>,
}

impl AppBarVisibilityMeasurement {
    /// Update from the application's frame callback using the bar's stable ID.
    pub fn advance(&mut self, bar_id: &str, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        let previous = *self;
        if let Some(layout) = frame.layout {
            *self = frame
                .dom
                .by_id(bar_id)
                .and_then(|id| {
                    let bar = layout.nodes.get(id.index())?.bounds;
                    if !bar.height.is_finite() || bar.height <= 0. {
                        return None;
                    }
                    let mut pending = vec![id];
                    let mut first_target_top = None;
                    while let Some(id) = pending.pop() {
                        let node = frame.dom.get(id).ok()?;
                        let bounds = layout.nodes.get(id.index())?.bounds;
                        let top = bounds.y - bar.y;
                        if node.is_focusable() && top.is_finite() && bounds.height > 0. {
                            first_target_top =
                                Some(first_target_top.map_or(top, |old: f32| old.min(top)));
                        }
                        pending.extend(frame.dom.children(id));
                    }
                    Some(Self {
                        height: Some(bar.height),
                        first_target_top,
                    })
                })
                .unwrap_or_default();
        }
        let changed = previous != *self;
        AnimationUpdate {
            rebuild: changed,
            request_next: changed || (frame.layout.is_none() && frame.dom.by_id(bar_id).is_some()),
        }
    }

    /// The last measured full height, before the viewport clips the bar.
    pub fn height(&self) -> Option<f32> {
        self.height
    }
}

impl Theme {
    /// Wrap an ordinary app bar in a measured, clipped visibility viewport.
    /// Keep the measurement and bar ID stable across updates. Before the first
    /// measurement a partly visible bar remains fully visible for one frame.
    /// A hidden bar takes no space. An app bar with clipped actions cannot
    /// receive input or accessibility until its controls are visible again.
    pub fn app_bar_with_visibility<M>(
        &self,
        bar_id: &str,
        bar: View<M>,
        visibility: AppBarVisibility<'_>,
        measurement: &AppBarVisibilityMeasurement,
    ) -> View<M> {
        let fraction = if visibility.fraction.is_finite() {
            visibility.fraction.clamp(0., 1.)
        } else {
            1.
        };
        let id = format!("{bar_id}-visibility");
        let mut style = Style::column().width(Length::Percent(1.)).clip(true);
        let mut content_style = Style::column().width(Length::Percent(1.));
        if let Some(height) = measurement.height {
            content_style = content_style.absolute(Insets {
                left: Length::Px(0.),
                top: Length::Px(-height * (1. - fraction)),
                ..Insets::default()
            });
        }
        if fraction == 0. {
            style.height = Length::Px(0.);
        } else if let Some(height) = measurement.height {
            style.height = Length::Px(height * fraction);
        }
        let viewport = View::new(Node::new(Role::Group, "").id(id).styled(style))
            .children([View::new(Node::new(Role::Group, "").styled(content_style)).children([bar])])
            .observe_scroll_geometry();
        let clips_actions = measurement
            .height
            .zip(measurement.first_target_top)
            .is_some_and(|(height, top)| height * (1. - fraction) > top);
        if fraction == 0. || clips_actions {
            viewport.without_interaction(visibility.focus_fallback)
        } else {
            viewport
        }
    }

    /// A named 48 dp tap target with a fixed 24 dp icon for app bar slots.
    pub fn app_bar_icon_button<M>(
        &self,
        id: &str,
        label: &str,
        icon: &str,
        disabled: bool,
        on_press: M,
    ) -> View<M> {
        self.icon_button_with_text_scaling(
            id,
            label,
            (icon, TextScaling::Fixed),
            IconButtonKind::Standard,
            None,
            disabled,
            on_press,
        )
        .accessible_activation()
    }

    /// A leading navigation action on an ordinary top app bar.
    pub fn app_bar_leading_icon_button<M>(
        &self,
        id: &str,
        label: &str,
        icon: &str,
        disabled: bool,
        on_press: M,
    ) -> View<M> {
        let mut theme = *self;
        theme.colors.on_surface_variant = self.colors.on_surface;
        theme.app_bar_icon_button(id, label, icon, disabled, on_press)
    }

    /// Create a Material 3 app bar.
    ///
    /// Place it above the page's scroll container. Keep the same `id` and
    /// control IDs as the bar changes state. Flexible bars move a single
    /// heading from below the actions to their row as they collapse.
    /// The caller sets the collapse fraction and the scrolled state.
    ///
    /// Reserves `{id}-title`, `{id}-subtitle`, `{id}-leading`,
    /// `{id}-actions` and `{id}-controls`.
    ///
    /// [Material 3 app bars](https://m3.material.io/components/app-bars/overview)
    pub fn app_bar<M>(&self, options: AppBarOptions<'_>, content: AppBarContent<M>) -> View<M> {
        self.app_bar_impl(options, content, None)
    }

    /// Build an Expressive app bar with explicit text alignment. Scrolled
    /// separation uses fill only. Caller-authored slots retain their views.
    pub fn expressive_app_bar<M>(
        &self,
        options: AppBarOptions<'_>,
        content: AppBarContent<M>,
        alignment: AppBarTitleAlignment,
    ) -> View<M> {
        self.app_bar_impl(options, content, Some(alignment))
    }

    fn app_bar_impl<M>(
        &self,
        options: AppBarOptions<'_>,
        content: AppBarContent<M>,
        alignment: Option<AppBarTitleAlignment>,
    ) -> View<M> {
        let AppBarContent {
            leading,
            actions,
            search,
        } = content;
        let collapse = if options.kind.flexible() && options.collapse.is_finite() {
            options.collapse.clamp(0., 1.)
        } else {
            0.
        };
        let lower_heading = options.kind.flexible() && collapse < 0.5;
        let centered = alignment.map_or(options.kind == AppBarKind::CenterAligned, |value| {
            value == AppBarTitleAlignment::Center
        });
        let has_leading = leading.is_some();
        let has_actions = !actions.is_empty();
        let outer_width = centered.then(|| {
            let slots = actions.len().max(usize::from(has_leading));
            (slots as f32 * CONTROL_SIZE).max(EDGE_SPACE * 2.)
        });
        let leading_style = outer_lane(outer_width, has_leading);
        let actions_style = outer_lane(outer_width, has_actions).justify(Align::End);
        let leading = View::new(logical_row(
            Node::new(Role::Group, "")
                .id(format!("{}-leading", options.id))
                .styled(leading_style),
            options.direction,
        ))
        .children(leading);
        let actions = View::new(logical_row(
            Node::new(Role::Group, "")
                .id(format!("{}-actions", options.id))
                .styled(actions_style),
            options.direction,
        ))
        .children(actions);
        let has_search = options.kind == AppBarKind::Search && search.is_some();
        let expressive_search = has_search && alignment.is_some();
        let middle = if lower_heading {
            None
        } else if has_search {
            search
        } else {
            Some(self.app_bar_heading(options, centered, false, collapse, alignment.is_some()))
        };
        let middle = View::new(Node::new(Role::Group, "").styled(
            Style::column().width(Length::Px(0.)).grow(1.).align(
                if centered || expressive_search {
                    Align::Center
                } else {
                    Align::Stretch
                },
            ),
        ))
        .children(middle);
        let mut row = Style::row()
            .width(Length::Percent(1.))
            .padding(EDGE_SPACE)
            .gap(if expressive_search {
                SEARCH_LANE_GAP
            } else {
                EDGE_SPACE
            })
            .align(Align::Center);
        let small_height = self
            .density
            .resolve(surface_material_tokens::components::app_bar::SMALL_DENSITY_HEIGHT);
        row.min_height = if lower_heading {
            small_height - 16. * collapse
        } else {
            small_height
        };
        let controls = View::new(logical_row(
            Node::new(Role::Group, "")
                .id(format!("{}-controls", options.id))
                .styled(row),
            options.direction,
        ))
        .children([leading, middle, actions]);
        let mut style = Style::column()
            .width(Length::Percent(1.))
            .background(if options.scrolled {
                self.colors.surface_container
            } else {
                self.colors.surface
            })
            .transition(STATE_CHANGE);
        let expanded_space = options.collapse_distance() * (1. - collapse);
        style.min_height = small_height + expanded_space;
        let heading = lower_heading.then(|| {
            // The title row and bottom space shrink before the heading moves
            // into the controls. Their measured minimums still fit large text.
            let mut label_row = Style::row().gap(16.);
            label_row.min_height = (expanded_space + 16. * collapse).max(0.);
            let title_flow = View::new(
                Node::new(Role::Group, "").styled(
                    Style::column()
                        .width(Length::Px(0.))
                        .grow(1.)
                        .justify(Align::End),
                ),
            )
            .children([
                self.app_bar_heading(options, centered, true, collapse, alignment.is_some()),
                View::new(
                    Node::new(Role::Group, "")
                        .styled(Style::column().height(Length::Px(12. * (1. - 2. * collapse)))),
                ),
            ]);
            View::new(Node::new(Role::Group, "").styled(label_row)).children([
                View::new(Node::new(Role::Group, "")),
                title_flow,
                View::new(Node::new(Role::Group, "")),
            ])
        });
        View::new(
            Node::new(Role::Group, if has_search { options.title } else { "" })
                .id(options.id)
                .styled(style),
        )
        .children(std::iter::once(controls).chain(heading))
    }

    /// Create the named Search trigger displayed in an app bar. It opens
    /// the caller's Search View on a click, Enter, Space or platform action.
    /// Its text is a label. It has no text editor or query state.
    pub fn app_bar_search_entry<M>(&self, id: &str, label: &str, on_press: M) -> View<M> {
        self.app_bar_search_entry_in_direction(id, label, LayoutDirection::LeftToRight, on_press)
    }

    /// Create a Search trigger with its icon at the logical start.
    pub fn app_bar_search_entry_in_direction<M>(
        &self,
        id: &str,
        label: &str,
        direction: LayoutDirection,
        on_press: M,
    ) -> View<M> {
        let text = View::new(
            Node::new(Role::Text, "")
                .text(label)
                .shrink_to_fit_width()
                .styled(
                    Style::default()
                        .with_text_style(typography::BODY_LARGE)
                        .foreground(self.colors.on_surface_variant),
                ),
        );
        let mut style = Style::row()
            .width(Length::Percent(1.))
            .padding(SEARCH_PADDING)
            .gap(SEARCH_PADDING)
            .align(Align::Center)
            .corners(shape::FULL)
            .foreground(self.colors.secondary)
            .background(self.colors.surface_container)
            .state_layer(self.colors.on_surface_variant)
            .transition(STATE_CHANGE);
        style.min_height = SEARCH_HEIGHT;
        View::new(logical_row(
            Node::new(Role::Button, label).id(id).styled(style),
            direction,
        ))
        .children([
            search_icon().view(VectorIconSize::Dp24, self.colors.on_surface),
            text,
        ])
        .on_press(on_press)
        .suppress_repeated_activation()
        .accessible_activation()
        .protect_composition_on_press()
        .cursor(CursorStyle::Pointer)
    }

    /// Build a single-line Search entry with logical-start or centered text.
    /// Supply a localized short visible label and the full accessible name.
    /// The passive text node uses the stable `{id}-label` ID.
    pub fn app_bar_search_entry_aligned<M>(
        &self,
        id: &str,
        label: &str,
        visible_label: &str,
        direction: LayoutDirection,
        alignment: AppBarTitleAlignment,
        on_press: M,
    ) -> View<M> {
        self.app_bar_search_entry_with_options(
            AppBarSearchEntryOptions {
                id,
                label,
                visible_label,
                direction,
                alignment,
                scrolled: false,
            },
            DisplayContrast::Normal,
            on_press,
        )
    }

    /// Build an adaptive Search entry that can use the host's forced colors.
    ///
    /// The entry fills the available lane through 312 dp. It grows beyond
    /// that width when half the available lane is greater than 312 dp.
    /// Its width and the label's alignment are independent.
    /// The passive label reserves `{id}-label`.
    pub fn app_bar_search_entry_with_options<M>(
        &self,
        options: AppBarSearchEntryOptions<'_>,
        contrast: DisplayContrast,
        on_press: M,
    ) -> View<M> {
        let AppBarSearchEntryOptions {
            id,
            label,
            visible_label,
            direction,
            alignment,
            scrolled,
        } = options;
        let forced = match contrast {
            DisplayContrast::Forced(colors) => Some(colors.canvas),
            _ => None,
        };
        let foreground = forced.map_or(self.colors.on_surface, |colors| colors.foreground);
        let label_ink = forced.map_or(self.colors.on_surface_variant, |colors| colors.foreground);
        let focus_ink = forced.map_or(self.colors.secondary, |colors| colors.foreground);
        let background = if scrolled {
            self.colors.surface_container_highest
        } else {
            self.colors.surface_container
        };

        let line = visible_label.lines().next().unwrap_or("");
        let text = View::new(
            Node::new(Role::Text, "")
                .id(format!("{id}-label"))
                .text(line)
                .styled(
                    Style::column()
                        .with_text_style(typography::BODY_LARGE)
                        .foreground(label_ink),
                ),
        )
        .without_interaction(None);
        let text = View::new(
            Node::new(Role::Group, "")
                // Give the measurement wrapper the same scaled line height
                // as its label, with no extra visible or accessible text.
                .text("")
                .measured_group(SearchEntryTextLayout {
                    alignment,
                    direction,
                })
                .styled(
                    Style::column()
                        .with_text_style(typography::BODY_LARGE)
                        .clip(true),
                ),
        )
        .children([text]);
        let icon = View::new(
            Node::new(Role::Group, "").fill_contour(
                search_icon()
                    .contour_dp(SEARCH_ICON, foreground)
                    .expect("valid Search icon"),
            ),
        )
        .without_interaction(None);
        let focus = View::new(
            Node::new(Role::Group, "")
                .styled(Style::column().corners(shape::FULL))
                .focus_outline_from_parent()
                .keyboard_focus_only()
                .focus_color(focus_ink)
                .focus_outline_width(3.),
        )
        .without_interaction(None);
        let mut style = Style::row()
            .corners(shape::FULL)
            .background(forced.map_or(background, |colors| colors.background))
            .state_layer(foreground)
            .transition(STATE_CHANGE);
        style.min_height = SEARCH_HEIGHT;
        if let Some(colors) = forced {
            style = style.border(1., colors.foreground);
        }
        View::new(logical_row(
            Node::new(Role::Button, label)
                .id(id)
                .styled(style)
                .measured_group(SearchEntryLayout {
                    direction,
                    alignment,
                })
                .press_ripple(None)
                .state_layer_alphas(20, 26, 26)
                .keyboard_focus_only()
                .focus_color(surface::Color::TRANSPARENT),
            direction,
        ))
        .children([icon, text, focus])
        .on_press(on_press)
        .accessible_activation()
        .accessibility_scroll_into_view()
        .focus_on_pointer_release()
        .protect_composition_on_press()
        .suppress_repeated_activation()
        .cursor(CursorStyle::Pointer)
    }

    fn app_bar_heading<M>(
        &self,
        options: AppBarOptions<'_>,
        centered: bool,
        lower: bool,
        collapse: f32,
        expressive: bool,
    ) -> View<M> {
        let (title_font, subtitle_font) = match options.kind {
            AppBarKind::MediumFlexible if lower => {
                (typography::HEADLINE_MEDIUM, typography::LABEL_LARGE)
            }
            AppBarKind::LargeFlexible if lower => {
                (typography::DISPLAY_SMALL, typography::TITLE_MEDIUM)
            }
            _ => (typography::TITLE_LARGE, typography::LABEL_MEDIUM),
        };
        let label_style = |font, target, color| {
            let mut style = Style::default()
                .with_text_style(interpolate_font(font, target, collapse))
                .foreground(color);
            style.max_width = Length::Percent(1.);
            if expressive {
                style.width = Length::Percent(1.);
            }
            style
        };
        let text_alignment = if centered {
            TextAlignment::Center
        } else if options.direction == LayoutDirection::RightToLeft {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        };
        let align_text = |node: Node| {
            if expressive {
                node.text_alignment(text_alignment)
            } else {
                node
            }
        };
        let title = View::new(align_text(
            Node::new(Role::Heading, options.title)
                .id(format!("{}-title", options.id))
                .text(options.title)
                .styled(label_style(
                    title_font,
                    typography::TITLE_LARGE,
                    self.colors.on_surface,
                )),
        ));
        let subtitle = options.subtitle.map(|subtitle| {
            View::new(align_text(
                Node::new(Role::Text, subtitle)
                    .id(format!("{}-subtitle", options.id))
                    .text(subtitle)
                    .styled(label_style(
                        subtitle_font,
                        typography::LABEL_MEDIUM,
                        self.colors.on_surface_variant,
                    )),
            ))
        });
        let align = if centered {
            Align::Center
        } else if options.direction == LayoutDirection::RightToLeft {
            Align::End
        } else {
            Align::Start
        };
        let mut style = Style::column().align(align);
        style.max_width = Length::Percent(1.);
        if expressive {
            style.width = Length::Percent(1.);
        }
        View::new(Node::new(Role::Group, "").styled(style))
            .children(std::iter::once(title).chain(subtitle))
    }
}

#[derive(Debug)]
struct SearchEntryLayout {
    direction: LayoutDirection,
    alignment: AppBarTitleAlignment,
}

impl MeasuredGroupLayout for SearchEntryLayout {
    fn places_measured_groups(&self) -> bool {
        true
    }

    fn measure(
        &self,
        children: &[&Node],
        available_width: Option<f32>,
        _: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        let available = available_width.unwrap_or(SEARCH_FULL_WIDTH_LIMIT);
        let width = available.min(SEARCH_FULL_WIDTH_LIMIT.max(available / 2.));
        let line_height = children[1].style().line_height.unwrap_or(24.);
        (width, SEARCH_HEIGHT.max(line_height + 2. * SEARCH_PADDING))
    }

    fn place(
        &self,
        _: &[&Node],
        (width, height): (f32, f32),
        _: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        let label_start = SEARCH_PADDING + SEARCH_ICON + SEARCH_PADDING;
        let label_end = if self.alignment == AppBarTitleAlignment::Center {
            label_start
        } else {
            SEARCH_PADDING
        };
        let label_width = (width - label_start - label_end).max(0.);
        let label_height = (height - 2. * SEARCH_PADDING).max(0.);
        let physical_start = |start, item_width| {
            if self.direction == LayoutDirection::RightToLeft {
                width - start - item_width
            } else {
                start
            }
        };
        vec![
            Rect::new(
                physical_start(SEARCH_PADDING, SEARCH_ICON),
                (height - SEARCH_ICON) / 2.,
                SEARCH_ICON,
                SEARCH_ICON,
            ),
            Rect::new(
                physical_start(label_start, label_width),
                SEARCH_PADDING,
                label_width,
                label_height,
            ),
            Rect::new(
                -SEARCH_FOCUS_OUTSET,
                -SEARCH_FOCUS_OUTSET,
                width + 2. * SEARCH_FOCUS_OUTSET,
                height + 2. * SEARCH_FOCUS_OUTSET,
            ),
        ]
    }
}

#[derive(Debug)]
pub(crate) struct SearchEntryTextLayout {
    alignment: AppBarTitleAlignment,
    direction: LayoutDirection,
}

impl SearchEntryTextLayout {
    pub(crate) fn leading(direction: LayoutDirection) -> Self {
        Self {
            alignment: AppBarTitleAlignment::Start,
            direction,
        }
    }
}

impl MeasuredGroupLayout for SearchEntryTextLayout {
    fn measure(
        &self,
        children: &[&Node],
        available_width: Option<f32>,
        fonts: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        let node = children[0];
        let (width, height) = fonts.measure_text(
            node.text_value().unwrap_or(""),
            &node.style().text_style(),
            None,
        );
        (available_width.unwrap_or(width).min(width), height)
    }

    fn place(
        &self,
        children: &[&Node],
        size: (f32, f32),
        fonts: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        let node = children[0];
        let (width, height) = fonts.measure_text(
            node.text_value().unwrap_or(""),
            &node.style().text_style(),
            None,
        );
        let x = match (self.alignment, self.direction) {
            (AppBarTitleAlignment::Center, _) => (size.0 - width) / 2.,
            (AppBarTitleAlignment::Start, LayoutDirection::LeftToRight) => 0.,
            (AppBarTitleAlignment::Start, LayoutDirection::RightToLeft) => size.0 - width,
        };
        vec![Rect::new(x, (size.1 - height).max(0.) / 2., width, height)]
    }
}

fn outer_lane(centered_width: Option<f32>, has_controls: bool) -> Style {
    let mut style = Style::row().wrap(true).align(Align::Center);
    if let Some(width) = centered_width {
        style.width = Length::Px(width);
        style.max_width = Length::Percent(0.375);
    } else if has_controls {
        style.max_width = Length::Percent(0.5);
    } else {
        style.width = Length::Px(EDGE_SPACE * 2.);
    }
    style
}

fn logical_row(node: Node, direction: LayoutDirection) -> Node {
    match direction {
        LayoutDirection::LeftToRight => node,
        LayoutDirection::RightToLeft => node.reverse_row(),
    }
}

fn interpolate_font(mut style: TextStyle, target: TextStyle, progress: f32) -> TextStyle {
    style.font_size += (target.font_size - style.font_size) * progress;
    if let (Some(from), Some(to)) = (style.line_height, target.line_height) {
        style.line_height = Some(from + (to - from) * progress);
    }
    style
}

pub(crate) fn search_icon() -> &'static VectorIcon {
    static ICON: std::sync::OnceLock<VectorIcon> = std::sync::OnceLock::new();
    ICON.get_or_init(|| {
        let outer = [
            [3., 7.],
            [7., 3.],
            [12., 3.],
            [16., 7.],
            [16., 12.],
            [21., 17.],
            [19., 19.],
            [14., 14.],
            [12., 16.],
            [7., 16.],
            [3., 12.],
        ];
        let hole = [
            [5., 8.],
            [8., 5.],
            [11., 5.],
            [14., 8.],
            [14., 11.],
            [11., 14.],
            [8., 14.],
            [5., 11.],
        ];
        VectorIcon::from_contours(
            [outer.as_slice(), hole.as_slice()].map(|path| path.iter().copied()),
        )
        .expect("valid Search icon")
    })
}
