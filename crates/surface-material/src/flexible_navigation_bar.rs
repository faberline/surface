//! Compact and medium Material 3 Expressive navigation bars.

use surface::{
    Align, Color, Insets, Length, MeasuredGroupLayout, Node, Rect, Role, Style, TextAlignment,
    TextMeasurer, TextStyle,
};
use surface_app::{
    AnimationFrame, AnimationUpdate, CursorStyle, SystemContrastColors, ToggleMotion, ToggleSpring,
    View,
};

use crate::{
    adaptive::WindowWidthSizeClass,
    badge::badge_headroom,
    components::navigation_indicator,
    motion::STATE_CHANGE,
    shape::{self, LayoutDirection},
    typography,
    vector_icon::VectorIconSize,
    BadgeBoundary, BadgeContent, BadgedAnchorOptions, ChoiceState, Elevation, NavigationRailItem,
    Theme, VectorIcon,
};

const MIN_HEIGHT: f32 = 64.;
const INDICATOR_WIDTH: f32 = 56.;
const VERTICAL_PADDING: f32 = 6.;
const LABEL_GAP: f32 = 4.;
const LABEL_INSET: f32 = 4.;
const DISABLED_ALPHA: u8 = 97;
const HORIZONTAL_CELL_WIDTH: f32 = 112.;
const HORIZONTAL_ICON_SIZE: f32 = 24.;
const HORIZONTAL_PILL_INSET: f32 = 16.;
const HORIZONTAL_PILL_Y_PADDING: f32 = 8.;
const HORIZONTAL_BAR_Y_PADDING: f32 = 12.;
const HORIZONTAL_ART_WIDTH: f32 = 2. * HORIZONTAL_PILL_INSET + HORIZONTAL_ICON_SIZE + LABEL_GAP;

/// The stable identity and layout of a flexible navigation bar.
pub struct FlexibleNavigationBarOptions<'a> {
    pub id: &'a str,
    /// The localized accessible name for the navigation landmark.
    pub name: &'a str,
    /// The exact width reserved for the bar, in logical pixels.
    pub available_width: f32,
    pub direction: LayoutDirection,
}

/// An application-owned destination and its decorative badge.
pub struct BadgedFlexibleNavigationBarItem<'a, M> {
    pub item: NavigationRailItem<'a, M>,
    pub badge: BadgeContent<'a>,
}

/// A destination with optional selected artwork and a decorative badge.
pub struct NavigationBarDestination<'a, M> {
    pub item: NavigationRailItem<'a, M>,
    pub selected_icon: Option<&'a VectorIcon>,
    pub badge: Option<BadgeContent<'a>>,
}

/// Retained selection indicator expansion.
pub struct NavigationBarMotion {
    selected: Option<String>,
    spring: ToggleMotion,
    progress: f32,
}
impl NavigationBarMotion {
    pub fn new(selected: Option<&str>) -> Self {
        Self {
            selected: selected.map(str::to_owned),
            spring: ToggleMotion::new(true),
            progress: 1.,
        }
    }
    pub fn advance(
        &mut self,
        frame: &AnimationFrame<'_>,
        selected: Option<&str>,
    ) -> AnimationUpdate {
        let changed = self.selected.as_deref() != selected;
        if changed {
            self.selected = selected.map(str::to_owned);
            self.spring = ToggleMotion::new(false);
            self.progress = 0.;
        }
        let old = self.progress;
        let (progress, moving) = self.spring.sample(
            true,
            frame.now_ms,
            frame.reduced_motion,
            ToggleSpring::StandardDefaultSpatial,
        );
        self.progress = progress;
        AnimationUpdate {
            rebuild: changed || old != progress,
            request_next: moving,
        }
    }
    pub fn progress_for(&self, id: &str, selected: bool) -> f32 {
        if !selected {
            0.
        } else if self.selected.as_deref() == Some(id) {
            self.progress
        } else {
            1.
        }
    }
}
pub(crate) fn indicator_lane<M>(id: &str, fill: Color, progress: f32) -> View<M> {
    let p = progress.clamp(0., 1.);
    View::new(
        Node::new(Role::Group, "")
            .id(format!("{id}-indicator-fill"))
            .styled(
                Style::default()
                    .width(Length::Percent(p))
                    .height(Length::Percent(1.))
                    .absolute(Insets {
                        left: Length::Percent((1. - p) / 2.),
                        top: Length::Px(0.),
                        ..Insets::default()
                    })
                    .corners(shape::FULL)
                    .background(fill),
            ),
    )
    .without_interaction(None)
}
fn horizontal_indicator_lane<M>(
    id: &str,
    fill: Color,
    progress: f32,
    direction: LayoutDirection,
) -> View<M> {
    let p = progress.clamp(0., 1.);
    let offset = Length::Px((HORIZONTAL_PILL_INSET + HORIZONTAL_ICON_SIZE / 2.) * (1. - p));
    let inset = match direction {
        LayoutDirection::LeftToRight => Insets {
            left: offset,
            top: Length::Px(0.),
            ..Insets::default()
        },
        LayoutDirection::RightToLeft => Insets {
            right: offset,
            top: Length::Px(0.),
            ..Insets::default()
        },
    };
    View::new(
        Node::new(Role::Group, "")
            .id(format!("{id}-indicator-fill"))
            .styled(
                Style::default()
                    .width(Length::Percent(p))
                    .height(Length::Percent(1.))
                    .absolute(inset)
                    .corners(shape::FULL)
                    .background(fill),
            ),
    )
    .without_interaction(None)
}
pub(crate) fn disabled_cue<M>(id: &str, ink: Color) -> View<M> {
    let dash = || {
        View::new(
            Node::new(Role::Group, "").styled(
                Style::default()
                    .width(Length::Px(4.))
                    .height(Length::Px(2.))
                    .background(ink),
            ),
        )
        .without_interaction(None)
    };
    View::new(
        Node::new(Role::Group, "")
            .id(format!("{id}-disabled-cue"))
            .styled(Style::row().gap(2.).absolute(Insets {
                left: Length::Px(8.),
                bottom: Length::Px(2.),
                ..Insets::default()
            })),
    )
    .children([dash(), dash(), dash()])
    .without_interaction(None)
}
impl Theme {
    /// Build a compact bar with optional host colors and selected artwork.
    pub fn flexible_navigation_bar_with_contrast<'a, M: 'a>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = NavigationBarDestination<'a, M>>,
        colors: Option<SystemContrastColors>,
    ) -> Option<View<M>> {
        self.compact_flexible_bar(
            options,
            items,
            |entry| {
                let mut item = entry.item;
                if item.state.selected {
                    if let Some(icon) = entry.selected_icon {
                        item.icon = icon;
                    }
                }
                (item, entry.badge)
            },
            colors,
            None,
        )
    }

    /// Build a medium bar with optional host colors and selected artwork.
    pub fn horizontal_flexible_navigation_bar_with_contrast<'a, M: 'a>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = NavigationBarDestination<'a, M>>,
        colors: Option<SystemContrastColors>,
    ) -> Option<View<M>> {
        self.horizontal_flexible_bar(
            options,
            items,
            |entry| {
                let mut item = entry.item;
                if item.state.selected {
                    if let Some(icon) = entry.selected_icon {
                        item.icon = icon;
                    }
                }
                (item, entry.badge)
            },
            colors,
            None,
        )
    }

    pub fn flexible_navigation_bar_with_motion<'a, M: 'a>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = NavigationBarDestination<'a, M>>,
        colors: Option<SystemContrastColors>,
        motion: &NavigationBarMotion,
    ) -> Option<View<M>> {
        self.compact_flexible_bar(
            options,
            items,
            |entry| {
                let mut item = entry.item;
                if item.state.selected {
                    if let Some(icon) = entry.selected_icon {
                        item.icon = icon;
                    }
                }
                (item, entry.badge)
            },
            colors,
            Some(motion),
        )
    }
    pub fn horizontal_flexible_navigation_bar_with_motion<'a, M: 'a>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = NavigationBarDestination<'a, M>>,
        colors: Option<SystemContrastColors>,
        motion: &NavigationBarMotion,
    ) -> Option<View<M>> {
        self.horizontal_flexible_bar(
            options,
            items,
            |entry| {
                let mut item = entry.item;
                if item.state.selected {
                    if let Some(icon) = entry.selected_icon {
                        item.icon = icon;
                    }
                }
                (item, entry.badge)
            },
            colors,
            Some(motion),
        )
    }

    /// Build a compact Expressive bar with vertical icon and label stacks.
    ///
    /// Supply three to five destinations in reading order and update the
    /// current page when a destination sends its message. Tab visits each
    /// enabled destination. A press sends its message without changing the
    /// caller's state directly. The visible label wraps and grows with text.
    /// The caller positions the bar within the viewport.
    ///
    /// Returns `None` outside compact width or when the width cannot contain
    /// one 56 dp indicator per destination. Use a different layout in those
    /// cases.
    pub fn flexible_navigation_bar<'a, M: 'a>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = NavigationRailItem<'a, M>>,
    ) -> Option<View<M>> {
        self.compact_flexible_bar(options, items, |item| (item, None), None, None)
    }

    fn compact_flexible_bar<'a, M: 'a, Item>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = Item>,
        split: impl FnMut(Item) -> (NavigationRailItem<'a, M>, Option<BadgeContent<'a>>),
        colors: Option<SystemContrastColors>,
        motion: Option<&NavigationBarMotion>,
    ) -> Option<View<M>> {
        let width = options.available_width;
        if WindowWidthSizeClass::from_dp(width) != Some(WindowWidthSizeClass::Compact) {
            return None;
        }
        let items: Vec<_> = items.into_iter().take(6).map(split).collect();
        if !(3..=5).contains(&items.len()) || width < INDICATOR_WIDTH * items.len() as f32 {
            return None;
        }

        let bar = self.flexible_bar_node(&options, Align::Start, colors);
        let fraction = 1. / items.len() as f32;
        let label_width = width * fraction - 2. * LABEL_INSET;
        Some(
            View::new(bar).children(items.into_iter().map(|(item, badge)| {
                self.flexible_navigation_destination(
                    item,
                    (fraction, label_width),
                    badge,
                    options.direction,
                    colors,
                    motion,
                )
            })),
        )
    }

    /// Build a centered Expressive bar with logical-leading icons in medium windows.
    ///
    /// Supply three to five destinations in reading order and let the caller
    /// own the current page. Each enabled destination has its own Tab stop.
    /// The 112 dp hit cells stay fixed as the outer margins grow. A long label
    /// wraps within its pill and can increase the height of the bar.
    /// Returns `None` below 600 dp, at 840 dp or above, or for an invalid item count.
    pub fn horizontal_flexible_navigation_bar<'a, M: 'a>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = NavigationRailItem<'a, M>>,
    ) -> Option<View<M>> {
        self.horizontal_flexible_bar(options, items, |item| (item, None), None, None)
    }

    fn horizontal_flexible_bar<'a, M: 'a, Item>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = Item>,
        split: impl FnMut(Item) -> (NavigationRailItem<'a, M>, Option<BadgeContent<'a>>),
        colors: Option<SystemContrastColors>,
        motion: Option<&NavigationBarMotion>,
    ) -> Option<View<M>> {
        if WindowWidthSizeClass::from_dp(options.available_width)
            != Some(WindowWidthSizeClass::Medium)
        {
            return None;
        }
        let items: Vec<_> = items.into_iter().take(6).map(split).collect();
        if !(3..=5).contains(&items.len()) {
            return None;
        }
        let bar = self.flexible_bar_node(&options, Align::Center, colors);
        Some(
            View::new(bar).children(items.into_iter().map(|(item, badge)| {
                self.horizontal_flexible_destination(item, options.direction, badge, colors, motion)
            })),
        )
    }

    /// Compact flexible bar with application-owned decorative badge states.
    /// Put the full localized status in each item's accessible name.
    pub fn flexible_navigation_bar_with_badges<'a, M: 'a>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = BadgedFlexibleNavigationBarItem<'a, M>>,
    ) -> Option<View<M>> {
        self.compact_flexible_bar(
            options,
            items,
            |entry| (entry.item, Some(entry.badge)),
            None,
            None,
        )
    }

    /// Medium flexible bar with application-owned decorative badge states.
    /// Put the full localized status in each item's accessible name.
    pub fn horizontal_flexible_navigation_bar_with_badges<'a, M: 'a>(
        &self,
        options: FlexibleNavigationBarOptions<'_>,
        items: impl IntoIterator<Item = BadgedFlexibleNavigationBarItem<'a, M>>,
    ) -> Option<View<M>> {
        self.horizontal_flexible_bar(
            options,
            items,
            |entry| (entry.item, Some(entry.badge)),
            None,
            None,
        )
    }

    fn flexible_bar_node(
        &self,
        options: &FlexibleNavigationBarOptions<'_>,
        justify: Align,
        colors: Option<SystemContrastColors>,
    ) -> Node {
        let mut style = Style::row()
            .width(Length::Px(options.available_width))
            .align(Align::Stretch)
            .justify(justify)
            .background(colors.map_or(self.colors.surface_container, |c| c.canvas.background));
        style.min_height = MIN_HEIGHT;
        let node = Node::new(Role::Navigation, options.name)
            .id(options.id)
            .styled(style);
        let node = if colors.is_some() {
            node
        } else {
            node.box_shadows(self.elevation(Elevation::Level2))
        };
        physical_row(node, options.direction)
    }

    fn flexible_navigation_destination<M>(
        &self,
        item: NavigationRailItem<'_, M>,
        widths: (f32, f32),
        badge: Option<BadgeContent<'_>>,
        direction: LayoutDirection,
        colors: Option<SystemContrastColors>,
        motion: Option<&NavigationBarMotion>,
    ) -> View<M> {
        let (width_fraction, label_width) = widths;
        let (icon_ink, label_ink, caption) =
            self.flexible_destination_ink(item.state, self.colors.secondary, colors);
        let label_ink = colors.map_or(label_ink, |c| {
            if item.state.disabled {
                c.disabled_text.unwrap_or(c.canvas.foreground)
            } else {
                c.canvas.foreground
            }
        });
        let art = item.icon.view(VectorIconSize::Dp24, icon_ink);
        let art = if let Some(content) = badge {
            self.navigation_badged_anchor(
                art,
                content,
                BadgedAnchorOptions {
                    direction,
                    ..Default::default()
                },
                Some((item.id, BadgeBoundary::Owner)),
            )
        } else {
            art
        };
        let fill = if item.state.selected {
            colors.map_or(self.colors.secondary_container, |c| c.highlight.background)
        } else {
            Color::TRANSPARENT
        };
        let lane = motion
            .map(|m| indicator_lane(item.id, fill, m.progress_for(item.id, item.state.selected)));
        let indicator =
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("{}-indicator", item.id))
                    .styled(
                        navigation_indicator(self, INDICATOR_WIDTH, item.state.selected)
                            .background(if motion.is_some() {
                                Color::TRANSPARENT
                            } else {
                                fill
                            })
                            .state_layer(colors.map_or(self.colors.on_secondary_container, |c| {
                                c.canvas.foreground
                            })),
                    )
                    .state_layer_alphas(20, 26, 26),
            )
            .children(
                lane.into_iter().chain([art]).chain(
                    colors
                        .filter(|_| item.state.disabled)
                        .map(|c| disabled_cue(item.id, c.canvas.foreground)),
                ),
            )
            .without_interaction(None);
        let label = View::new(
            Node::new(Role::Text, "")
                .id(format!("{}-label", item.id))
                .text(item.label)
                .text_alignment(TextAlignment::Center)
                .styled(
                    Style::column()
                        .width(Length::Px(label_width))
                        .with_text_style(caption)
                        .foreground(label_ink),
                ),
        )
        .without_interaction(None);
        self.flexible_destination_button(
            item,
            colors,
            motion.is_some(),
            Style::column()
                .align(Align::Center)
                .width(Length::Percent(width_fraction)),
            badge
                .is_some()
                .then(|| badge_headroom(4.))
                .into_iter()
                .chain([
                    spacer(VERTICAL_PADDING),
                    indicator,
                    spacer(LABEL_GAP),
                    label,
                    spacer(VERTICAL_PADDING),
                ]),
        )
    }

    fn horizontal_flexible_destination<M>(
        &self,
        item: NavigationRailItem<'_, M>,
        direction: LayoutDirection,
        badge: Option<BadgeContent<'_>>,
        colors: Option<SystemContrastColors>,
        motion: Option<&NavigationBarMotion>,
    ) -> View<M> {
        let (icon_ink, label_ink, caption) =
            self.flexible_destination_ink(item.state, self.colors.on_secondary_container, colors);
        let fill = if item.state.selected {
            colors.map_or(self.colors.secondary_container, |c| c.highlight.background)
        } else {
            Color::TRANSPARENT
        };
        let icon = View::new(
            Node::new(Role::Group, "")
                .styled(
                    Style::row()
                        .width(Length::Px(HORIZONTAL_ICON_SIZE))
                        .height(Length::Px(HORIZONTAL_ICON_SIZE))
                        .clip(true),
                )
                .fill_contour(
                    item.icon
                        .contour_dp(HORIZONTAL_ICON_SIZE, icon_ink)
                        .expect("validated icon contour"),
                ),
        );
        let label = View::new(
            Node::new(Role::Text, "")
                .id(format!("{}-label", item.id))
                .text(item.label)
                .text_alignment(match direction {
                    LayoutDirection::LeftToRight => TextAlignment::Left,
                    LayoutDirection::RightToLeft => TextAlignment::Right,
                })
                .styled(
                    Style::column()
                        .with_text_style(caption)
                        .foreground(label_ink),
                ),
        );
        let wrapped =
            badge.is_some() || motion.is_some() || (colors.is_some() && item.state.disabled);
        let indicator =
            View::new(
                Node::new(Role::Group, "")
                    .id(format!(
                        "{}-{}",
                        item.id,
                        if wrapped {
                            "indicator-content"
                        } else {
                            "indicator"
                        }
                    ))
                    .styled(
                        Style::row()
                            .corners(shape::FULL)
                            .background(if wrapped { Color::TRANSPARENT } else { fill })
                            .state_layer(colors.map_or(self.colors.on_secondary_container, |c| {
                                c.canvas.foreground
                            }))
                            .transition(STATE_CHANGE),
                    )
                    .state_layer_alphas(20, 26, 26)
                    .measured_group(HorizontalPill {
                        direction,
                        badged: badge.is_some(),
                    }),
            )
            .children([icon, label])
            .without_interaction(None);
        let indicator = if wrapped {
            let inset = match direction {
                LayoutDirection::LeftToRight => Insets {
                    left: Length::Px(HORIZONTAL_PILL_INSET),
                    top: Length::Px(HORIZONTAL_PILL_Y_PADDING),
                    ..Insets::default()
                },
                LayoutDirection::RightToLeft => Insets {
                    right: Length::Px(HORIZONTAL_PILL_INSET),
                    top: Length::Px(HORIZONTAL_PILL_Y_PADDING),
                    ..Insets::default()
                },
            };
            let overlay = badge.map(|content| {
                let anchor = View::new(
                    Node::new(Role::Group, "").styled(
                        Style::default()
                            .width(Length::Px(HORIZONTAL_ICON_SIZE))
                            .height(Length::Px(HORIZONTAL_ICON_SIZE)),
                    ),
                );
                View::new(
                    Node::new(Role::Group, "").styled(
                        Style::default()
                            .width(Length::Px(HORIZONTAL_ICON_SIZE))
                            .height(Length::Px(HORIZONTAL_ICON_SIZE))
                            .absolute(inset),
                    ),
                )
                .children([self.navigation_badged_anchor(
                    anchor,
                    content,
                    BadgedAnchorOptions {
                        direction,
                        ..Default::default()
                    },
                    Some((item.id, BadgeBoundary::Owner)),
                )])
                .without_interaction(None)
            });
            let lane = motion.map(|m| {
                horizontal_indicator_lane(
                    item.id,
                    fill,
                    m.progress_for(item.id, item.state.selected),
                    direction,
                )
            });
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("{}-indicator", item.id))
                    .shrink_to_fit_width()
                    .styled(
                        Style::column()
                            .align(Align::Start)
                            .corners(shape::FULL)
                            .background(if motion.is_some() {
                                Color::TRANSPARENT
                            } else {
                                fill
                            })
                            .state_layer(colors.map_or(self.colors.on_secondary_container, |c| {
                                c.canvas.foreground
                            }))
                            .transition(STATE_CHANGE),
                    )
                    .state_layer_alphas(20, 26, 26),
            )
            .children(
                lane.into_iter().chain([indicator]).chain(overlay).chain(
                    colors
                        .filter(|_| item.state.disabled)
                        .map(|c| disabled_cue(item.id, c.canvas.foreground)),
                ),
            )
            .without_interaction(None)
        } else {
            indicator
        };
        self.flexible_destination_button(
            item,
            colors,
            motion.is_some(),
            Style::column()
                .align(Align::Center)
                .justify(Align::Center)
                .width(Length::Px(HORIZONTAL_CELL_WIDTH)),
            badge
                .is_some()
                .then(|| badge_headroom(0.))
                .into_iter()
                .chain([
                    spacer(HORIZONTAL_BAR_Y_PADDING),
                    indicator,
                    spacer(HORIZONTAL_BAR_Y_PADDING),
                ]),
        )
    }

    fn flexible_destination_ink(
        &self,
        state: ChoiceState,
        active_label: Color,
        colors: Option<SystemContrastColors>,
    ) -> (Color, Color, TextStyle) {
        let inactive = self.colors.on_surface_variant;
        let (icon, label) = if state.disabled {
            let Color(red, green, blue, _) = inactive;
            let disabled = Color(red, green, blue, DISABLED_ALPHA);
            (disabled, disabled)
        } else if state.selected {
            (self.colors.on_secondary_container, active_label)
        } else {
            (inactive, inactive)
        };
        let (icon, label) = if let Some(c) = colors {
            if state.disabled {
                let ink = c.disabled_text.unwrap_or(c.canvas.foreground);
                (ink, ink)
            } else if state.selected {
                (c.highlight.foreground, c.highlight.foreground)
            } else {
                (c.canvas.foreground, c.canvas.foreground)
            }
        } else {
            (icon, label)
        };
        let caption = if state.selected {
            typography::LABEL_MEDIUM_EMPHASIZED
        } else {
            typography::LABEL_MEDIUM
        };
        (icon, label, caption)
    }

    fn flexible_destination_button<M>(
        &self,
        item: NavigationRailItem<'_, M>,
        colors: Option<SystemContrastColors>,
        moving_indicator: bool,
        style: Style,
        children: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        let state = item.state;
        let mut node = Node::new(Role::Button, item.name())
            .id(item.id)
            .selected(state.selected)
            .current_page(state.selected)
            .disabled(state.disabled)
            .focus_color(colors.map_or(self.colors.secondary, |c| c.canvas.foreground))
            .focus_outline_width(3.)
            .styled(style);
        {
            node = if moving_indicator {
                node.press_ripple_to_after(
                    format!("{}-indicator", item.id),
                    format!("{}-indicator-fill", item.id),
                )
            } else {
                node.press_ripple_to(format!("{}-indicator", item.id))
            };
        }
        let destination = View::new(node).children(children);
        if state.disabled {
            destination
        } else {
            destination
                .on_press(item.message)
                .suppress_repeated_activation()
                .accessible_activation()
                .cursor(CursorStyle::Pointer)
        }
    }
}

fn physical_row(node: Node, direction: LayoutDirection) -> Node {
    match direction {
        LayoutDirection::LeftToRight => node,
        LayoutDirection::RightToLeft => node.reverse_row(),
    }
}

#[derive(Debug)]
struct HorizontalPill {
    direction: LayoutDirection,
    badged: bool,
}

impl MeasuredGroupLayout for HorizontalPill {
    fn measure(
        &self,
        children: &[&Node],
        _available_width: Option<f32>,
        fonts: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        let label = children[1];
        let text = label.text_value().unwrap_or_default();
        let styles = both_weights(label);
        let text_width = styles
            .iter()
            .map(|style| fonts.measure_text(text, style, None).0)
            .fold(0., f32::max)
            .ceil()
            .min(HORIZONTAL_CELL_WIDTH - HORIZONTAL_ART_WIDTH);
        let text_height = label_height(text, &styles, text_width, fonts);
        (
            HORIZONTAL_ART_WIDTH + text_width,
            HORIZONTAL_ICON_SIZE.max(text_height + if self.badged { 4. } else { 0. })
                + 2. * HORIZONTAL_PILL_Y_PADDING,
        )
    }

    fn place(
        &self,
        children: &[&Node],
        (width, height): (f32, f32),
        fonts: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        let label = children[1];
        let text_width = (width - HORIZONTAL_ART_WIDTH).max(0.);
        let text_height = label_height(
            label.text_value().unwrap_or_default(),
            &both_weights(label),
            text_width,
            fonts,
        );
        let (icon_x, label_x) = match self.direction {
            LayoutDirection::LeftToRight => (
                HORIZONTAL_PILL_INSET,
                HORIZONTAL_PILL_INSET + HORIZONTAL_ICON_SIZE + LABEL_GAP,
            ),
            LayoutDirection::RightToLeft => (
                width - HORIZONTAL_PILL_INSET - HORIZONTAL_ICON_SIZE,
                HORIZONTAL_PILL_INSET,
            ),
        };
        vec![
            Rect::new(
                icon_x,
                if self.badged {
                    HORIZONTAL_PILL_Y_PADDING
                } else {
                    (height - HORIZONTAL_ICON_SIZE) / 2.
                },
                HORIZONTAL_ICON_SIZE,
                HORIZONTAL_ICON_SIZE,
            ),
            Rect::new(
                label_x,
                if self.badged {
                    HORIZONTAL_PILL_Y_PADDING + 4.
                } else {
                    (height - text_height) / 2.
                },
                text_width,
                text_height,
            ),
        ]
    }
}

fn both_weights(label: &Node) -> [TextStyle; 2] {
    let scaled = label.style().text_style();
    // Reserve space for either weight so choosing a destination cannot reflow it.
    [
        typography::LABEL_MEDIUM.weight,
        typography::LABEL_MEDIUM_EMPHASIZED.weight,
    ]
    .map(|weight| TextStyle {
        weight,
        ..scaled.clone()
    })
}

fn label_height(
    text: &str,
    styles: &[TextStyle; 2],
    width: f32,
    fonts: &mut dyn TextMeasurer,
) -> f32 {
    styles
        .iter()
        .map(|style| fonts.measure_text(text, style, Some(width.max(1.))).1)
        .fold(0., f32::max)
        .ceil()
}

fn spacer<M>(height: f32) -> View<M> {
    View::new(Node::new(Role::Group, "").styled(Style::column().height(Length::Px(height))))
        .without_interaction(None)
}
