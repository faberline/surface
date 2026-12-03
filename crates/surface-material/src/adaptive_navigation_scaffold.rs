//! A shared page and persistent navigation for width-based Material layouts.

use surface::{Align, Length, Node, Role, Style};
use surface_app::{SystemContrastColors, View};

use crate::{
    adaptive::WindowWidthSizeClass, shape::LayoutDirection, BadgedFlexibleNavigationBarItem,
    FlexibleNavigationBarOptions, NavigationBarDestination, NavigationRailItem, Theme,
    WideNavigationRailMode,
};

/// Stable identities and exact logical size of an adaptive navigation scaffold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptiveNavigationScaffoldOptions<'a> {
    /// Stable ID of the scaffold.
    pub id: &'a str,
    /// Stable ID of the navigation landmark in every presentation.
    pub navigation_id: &'a str,
    /// Accessible name of the navigation landmark.
    pub name: &'a str,
    pub available_width: f32,
    pub available_height: f32,
    pub direction: LayoutDirection,
}

impl Theme {
    /// Use the optional bar colors and selected artwork below the Rail breakpoint.
    /// At wider sizes the existing Rail continues to own its normal rendering.
    pub fn adaptive_navigation_scaffold_with_bar_contrast<'a, M: 'a>(
        &self,
        options: AdaptiveNavigationScaffoldOptions<'_>,
        page: View<M>,
        items: impl IntoIterator<Item = NavigationBarDestination<'a, M>>,
        colors: Option<SystemContrastColors>,
    ) -> Option<View<M>> {
        self.adaptive_navigation_scaffold_bar_impl(options, page, items, colors, None)
    }

    /// Use retained indicator expansion in the compact and medium bar paths.
    pub fn adaptive_navigation_scaffold_with_bar_motion<'a, M: 'a>(
        &self,
        options: AdaptiveNavigationScaffoldOptions<'_>,
        page: View<M>,
        items: impl IntoIterator<Item = NavigationBarDestination<'a, M>>,
        colors: Option<SystemContrastColors>,
        motion: &crate::NavigationBarMotion,
    ) -> Option<View<M>> {
        self.adaptive_navigation_scaffold_bar_impl(options, page, items, colors, Some(motion))
    }

    fn adaptive_navigation_scaffold_bar_impl<'a, M: 'a>(
        &self,
        options: AdaptiveNavigationScaffoldOptions<'_>,
        page: View<M>,
        items: impl IntoIterator<Item = NavigationBarDestination<'a, M>>,
        colors: Option<SystemContrastColors>,
        motion: Option<&crate::NavigationBarMotion>,
    ) -> Option<View<M>> {
        let width_class = WindowWidthSizeClass::from_dp(options.available_width)?;
        if !options.available_height.is_finite() || options.available_height < 64. {
            return None;
        }
        let items: Vec<_> = items.into_iter().take(6).collect();
        if !(3..=5).contains(&items.len()) {
            return None;
        }
        let rail = width_class >= WindowWidthSizeClass::Expanded;
        let bar_options = FlexibleNavigationBarOptions {
            id: options.navigation_id,
            name: options.name,
            available_width: options.available_width,
            direction: options.direction,
        };
        let navigation = match width_class {
            WindowWidthSizeClass::Compact => {
                if let Some(motion) = motion {
                    self.flexible_navigation_bar_with_motion(bar_options, items, colors, motion)?
                } else {
                    self.flexible_navigation_bar_with_contrast(bar_options, items, colors)?
                }
            }
            WindowWidthSizeClass::Medium => {
                if let Some(motion) = motion {
                    self.horizontal_flexible_navigation_bar_with_motion(
                        bar_options,
                        items,
                        colors,
                        motion,
                    )?
                } else {
                    self.horizontal_flexible_navigation_bar_with_contrast(
                        bar_options,
                        items,
                        colors,
                    )?
                }
            }
            _ => self.scaffold_wide_navigation_rail(
                options.navigation_id,
                options.name,
                items.into_iter().map(|entry| {
                    let mut item = entry.item;
                    if item.state.selected {
                        if let Some(icon) = entry.selected_icon {
                            item.icon = icon;
                        }
                    }
                    if let Some(badge) = entry.badge {
                        self.wide_navigation_rail_item_with_badge(
                            WideNavigationRailMode::Collapsed,
                            options.direction,
                            item,
                            badge,
                        )
                    } else {
                        self.wide_navigation_rail_item_with_icon(
                            WideNavigationRailMode::Collapsed,
                            options.direction,
                            item,
                        )
                    }
                    .suppress_repeated_activation()
                    .accessibility_scroll_into_view()
                }),
            ),
        };
        Some(adaptive_scaffold_shell(options, page, navigation, rail))
    }

    /// Place one caller-owned page beside a leading rail or above a bottom bar.
    ///
    /// This width-only policy uses the vertical bar below 600 dp, the horizontal
    /// bar from 600 dp to below 840 dp, and the collapsed wide rail at 840 dp and
    /// above. The rail scrolls independently when its destinations do not fit.
    /// The rail uses one Tab stop with Up and Down to move focus. In a bar,
    /// Tab visits each enabled destination.
    ///
    /// Supply three to five destinations in reading order. Reuse their IDs and
    /// the page's IDs across resizes. The caller chooses the current page and
    /// handles activation. Each destination keeps its name and current-page
    /// state in every presentation.
    ///
    /// This reserves `{id}-content`, `{navigation_id}-scroll`, and
    /// `{navigation_id}-destinations`. Returns `None` for invalid dimensions,
    /// a height below the minimum 64 dp bar, or when the Compact bar cannot
    /// fit the requested count. Allow extra height for wrapped labels.
    pub fn adaptive_navigation_scaffold<'a, M: 'a>(
        &self,
        options: AdaptiveNavigationScaffoldOptions<'_>,
        page: View<M>,
        items: impl IntoIterator<Item = NavigationRailItem<'a, M>>,
    ) -> Option<View<M>> {
        let width_class = WindowWidthSizeClass::from_dp(options.available_width)?;
        if !options.available_height.is_finite() || options.available_height < 64. {
            return None;
        }
        let items: Vec<_> = items.into_iter().take(6).collect();
        if !(3..=5).contains(&items.len()) {
            return None;
        }

        let rail = width_class >= WindowWidthSizeClass::Expanded;
        let bar_options = FlexibleNavigationBarOptions {
            id: options.navigation_id,
            name: options.name,
            available_width: options.available_width,
            direction: options.direction,
        };
        let navigation = match width_class {
            WindowWidthSizeClass::Compact => self.flexible_navigation_bar(bar_options, items)?,
            WindowWidthSizeClass::Medium => {
                self.horizontal_flexible_navigation_bar(bar_options, items)?
            }
            _ => self.scaffold_wide_navigation_rail(
                options.navigation_id,
                options.name,
                items.into_iter().map(|item| {
                    self.wide_navigation_rail_item_with_icon(
                        WideNavigationRailMode::Collapsed,
                        options.direction,
                        item,
                    )
                    .suppress_repeated_activation()
                    .accessibility_scroll_into_view()
                }),
            ),
        };
        Some(adaptive_scaffold_shell(options, page, navigation, rail))
    }

    /// Place a caller-owned page beside adaptive navigation destinations with
    /// decorative badges.
    ///
    /// Use the same stable IDs, accessible names, selection state and messages
    /// as the unbadged scaffold. Put the full localized badge meaning in the
    /// destination's accessible name. The badge itself adds no accessibility
    /// stop. The caller owns badge changes and current-page state.
    ///
    /// This uses the same compact, medium and expanded breakpoints as
    /// [`adaptive_navigation_scaffold`](Self::adaptive_navigation_scaffold).
    /// It reserves the same scaffold and navigation IDs. It returns `None`
    /// for the same invalid sizes and destination counts.
    pub fn adaptive_navigation_scaffold_with_badges<'a, M: 'a>(
        &self,
        options: AdaptiveNavigationScaffoldOptions<'_>,
        page: View<M>,
        items: impl IntoIterator<Item = BadgedFlexibleNavigationBarItem<'a, M>>,
    ) -> Option<View<M>> {
        let width_class = WindowWidthSizeClass::from_dp(options.available_width)?;
        if !options.available_height.is_finite() || options.available_height < 64. {
            return None;
        }
        let items: Vec<_> = items.into_iter().take(6).collect();
        if !(3..=5).contains(&items.len()) {
            return None;
        }

        let rail = width_class >= WindowWidthSizeClass::Expanded;
        let bar_options = FlexibleNavigationBarOptions {
            id: options.navigation_id,
            name: options.name,
            available_width: options.available_width,
            direction: options.direction,
        };
        let navigation = match width_class {
            WindowWidthSizeClass::Compact => {
                self.flexible_navigation_bar_with_badges(bar_options, items)?
            }
            WindowWidthSizeClass::Medium => {
                self.horizontal_flexible_navigation_bar_with_badges(bar_options, items)?
            }
            _ => self.scaffold_wide_navigation_rail(
                options.navigation_id,
                options.name,
                items.into_iter().map(|entry| {
                    self.wide_navigation_rail_item_with_badge(
                        WideNavigationRailMode::Collapsed,
                        options.direction,
                        entry.item,
                        entry.badge,
                    )
                    .suppress_repeated_activation()
                    .accessibility_scroll_into_view()
                }),
            ),
        };
        Some(adaptive_scaffold_shell(options, page, navigation, rail))
    }
}

fn adaptive_scaffold_shell<M>(
    options: AdaptiveNavigationScaffoldOptions<'_>,
    page: View<M>,
    navigation: View<M>,
    rail: bool,
) -> View<M> {
    let style = if rail { Style::row() } else { Style::column() }
        .width(Length::Px(options.available_width))
        .height(Length::Px(options.available_height))
        .align(Align::Stretch);
    let mut shell = Node::new(Role::Group, "").id(options.id).styled(style);
    if rail && options.direction == LayoutDirection::RightToLeft {
        shell = shell.reverse_row();
    }
    let content_style = if rail {
        Style::column().width(Length::Px(0.))
    } else {
        Style::column().height(Length::Px(0.))
    };
    let content = View::new(
        Node::new(Role::Group, "")
            .id(format!("{}-content", options.id))
            .styled(content_style.grow(1.).clip(true)),
    )
    .children([page]);
    let children = if rail {
        [navigation, content]
    } else {
        [content, navigation]
    };
    View::new(shell).children(children)
}
