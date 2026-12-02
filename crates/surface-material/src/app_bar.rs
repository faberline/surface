//! Material 3 app bars for titles, navigation, actions and entry to Search.

use surface::{
    Align, Insets, Length, MeasuredGroupLayout, Node, Rect, Role, Style, TextAlignment,
    TextMeasurer, TextScaling, TextStyle,
};
use surface_app::{AnimationFrame, AnimationUpdate, CursorStyle, View};

use crate::{
    motion::STATE_CHANGE, shape, shape::LayoutDirection, typography, vector_icon::VectorIconSize,
    Elevation, IconButtonKind, Theme, VectorIcon,
};

const SMALL_HEIGHT: f32 = 64.;
const CONTROL_SIZE: f32 = 48.;
const EDGE_SPACE: f32 = 4.;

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
}

impl AppBarVisibilityMeasurement {
    /// Update from the application's frame callback using the bar's stable ID.
    pub fn advance(&mut self, bar_id: &str, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        let previous = self.height;
        if let Some(layout) = frame.layout {
            self.height = frame
                .dom
                .by_id(bar_id)
                .and_then(|id| layout.nodes.get(id.index()))
                .map(|node| node.bounds.height)
                .filter(|height| height.is_finite() && *height > 0.);
        }
        let changed = previous != self.height;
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
    /// A hidden bar takes no space and cannot receive input or accessibility.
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
        if fraction == 0. {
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
        let middle = if lower_heading {
            None
        } else if has_search {
            search
        } else {
            Some(self.app_bar_heading(options, centered, false, collapse, alignment.is_some()))
        };
        let middle = View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .width(Length::Px(0.))
                    .grow(1.)
                    .align(if centered {
                        Align::Center
                    } else {
                        Align::Stretch
                    }),
            ),
        )
        .children(middle);
        let mut row = Style::row()
            .width(Length::Percent(1.))
            .padding(EDGE_SPACE)
            .gap(EDGE_SPACE)
            .align(Align::Center);
        row.min_height = if lower_heading {
            SMALL_HEIGHT - 16. * collapse
        } else {
            SMALL_HEIGHT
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
        style.min_height = SMALL_HEIGHT + expanded_space;
        let elevation = if options.scrolled && alignment.is_none() {
            Elevation::Level2
        } else {
            Elevation::Level0
        };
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
                .styled(style)
                .box_shadows(self.elevation(elevation)),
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
            .padding(12.)
            .gap(12.)
            .align(Align::Center)
            .corners(shape::FULL)
            .foreground(self.colors.secondary)
            .background(self.colors.surface_container_high)
            .state_layer(self.colors.on_surface_variant)
            .transition(STATE_CHANGE);
        style.min_height = 56.;
        View::new(logical_row(
            Node::new(Role::Button, label)
                .id(id)
                .styled(style)
                .box_shadows(self.elevation(Elevation::Level3)),
            direction,
        ))
        .children([
            search_icon().view(VectorIconSize::Dp24, self.colors.on_surface),
            text,
        ])
        .on_press(on_press)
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
        let line = visible_label.lines().next().unwrap_or("");
        let text = View::new(
            Node::new(Role::Text, "")
                .id(format!("{id}-label"))
                .text(line)
                .styled(
                    Style::column()
                        .with_text_style(typography::BODY_LARGE)
                        .foreground(self.colors.on_surface_variant),
                ),
        )
        .without_interaction(None);
        let text = View::new(
            Node::new(Role::Group, "")
                .measured_group(SearchEntryTextLayout {
                    alignment,
                    direction,
                })
                .styled(Style::column().width(Length::Px(0.)).grow(1.).clip(true)),
        )
        .children([text]);
        let balance = View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .width(Length::Px(24.))
                    .height(Length::Px(24.)),
            ),
        )
        .without_interaction(None);
        let mut style = Style::row()
            .width(Length::Percent(1.))
            .padding(12.)
            .gap(12.)
            .align(Align::Center)
            .corners(shape::FULL)
            .foreground(self.colors.secondary)
            .background(self.colors.surface_container_high)
            .state_layer(self.colors.on_surface_variant)
            .transition(STATE_CHANGE);
        style.min_height = 56.;
        View::new(logical_row(
            Node::new(Role::Button, label).id(id).styled(style),
            direction,
        ))
        .children([
            search_icon().view(VectorIconSize::Dp24, self.colors.on_surface),
            text,
            balance,
        ])
        .on_press(on_press)
        .accessible_activation()
        .protect_composition_on_press()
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
struct SearchEntryTextLayout {
    alignment: AppBarTitleAlignment,
    direction: LayoutDirection,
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
