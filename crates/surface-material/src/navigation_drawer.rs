//! Directional Material navigation drawer and destinations.

use material_colors::{color::Argb, hct::Hct};
use surface::{Align, Color, Edges, FillContour, Insets, Length, Node, Role, Style, TextScaling};
use surface_app::{CursorStyle, HorizontalDrag, Roving, SystemContrastColors, View};

#[cfg(test)]
mod paint_tests;
mod swipe;
pub use swipe::NavigationDrawerSwipe;

use crate::{
    motion::STATE_CHANGE,
    shape::{self, LayoutDirection},
    typography,
    vector_icon::{VectorIconSize, CLOSE_ICON},
    ChoiceState, Elevation, Theme, VectorIcon,
};

// See the pinned AndroidX NavigationDrawerTokens linked on the public builder.
const MAX_WIDTH: f32 = 360.;
const SWIPE_EDGE: f32 = 24.;
const DISABLED_INK_ALPHA: u8 = 97;

/// A caller-controlled drawer destination with decorative vector art.
pub struct NavigationDrawerItem<'a, M> {
    pub id: &'a str,
    pub label: &'a str,
    /// The localized button name. A blank name falls back to `label`.
    pub accessible_name: &'a str,
    pub icon: &'a VectorIcon,
    pub direction: LayoutDirection,
    pub state: ChoiceState,
    pub message: M,
}

/// Localized names and placement for an open directional drawer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalNavigationDrawerOptions<'a> {
    /// Stable ID of the dialog.
    pub id: &'a str,
    /// Visible title and accessible dialog name.
    pub name: &'a str,
    /// Localized name of the destination group.
    pub navigation_name: &'a str,
    /// Localized name of the Close button.
    pub close_name: &'a str,
    /// Logical start edge of the panel and direction of the header.
    pub direction: LayoutDirection,
}

impl Theme {
    /// Build one drawer destination with a 24 dp vector icon and a wrapping label.
    ///
    /// Match the drawer's direction. The artwork and label are visual parts
    /// of a single accessible button. The application owns selection.
    pub fn navigation_drawer_item_with_icon<M>(
        &self,
        item: NavigationDrawerItem<'_, M>,
    ) -> View<M> {
        self.drawer_item(item, None)
    }

    /// A destination using host system colors.
    pub fn navigation_drawer_item_with_system_colors<M>(
        &self,
        item: NavigationDrawerItem<'_, M>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.drawer_item(item, Some(colors))
    }

    fn drawer_item<M>(
        &self,
        item: NavigationDrawerItem<'_, M>,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        let name = if item.accessible_name.trim().is_empty() {
            item.label
        } else {
            item.accessible_name
        };
        let ink = if item.state.disabled {
            let Color(r, g, b, _) = self.colors.on_surface;
            Color(r, g, b, DISABLED_INK_ALPHA)
        } else if item.state.selected {
            self.colors.on_secondary_container
        } else {
            self.colors.on_surface_variant
        };
        let ink = colors.map_or(ink, |c| {
            if item.state.disabled {
                c.disabled_text.unwrap_or(c.canvas.foreground)
            } else if item.state.selected {
                c.highlight.foreground
            } else {
                c.canvas.foreground
            }
        });
        let fill = if item.state.selected {
            colors.map_or(self.colors.secondary_container, |c| c.highlight.background)
        } else {
            Color::TRANSPARENT
        };
        let layer = if colors.is_some() || item.state.selected {
            ink
        } else {
            self.colors.on_surface
        };
        let min_height = self
            .density
            .resolve(surface_material_tokens::components::nav_drawer::ITEM_DENSITY_HEIGHT);
        // Keep vertical padding symmetric around the 24 dp icon (16 dp at Standard, 6 dp at Dense).
        let pad_y = ((min_height - 24.) * 0.5).max(4.);
        let mut style = Style::row()
            .align(Align::Center)
            .gap(12.)
            .width(Length::Percent(1.))
            .padding_edges(Edges {
                top: pad_y,
                right: 16.,
                bottom: pad_y,
                left: 16.,
            })
            .corners(shape::FULL)
            .background(fill)
            .state_layer(layer)
            .transition(STATE_CHANGE);
        style.min_height = min_height;
        let node = Node::new(Role::Button, name)
            .id(item.id)
            .selected(item.state.selected)
            .current_page(item.state.selected)
            .disabled(item.state.disabled)
            .text_scaling(TextScaling::Expand)
            .focus_color(colors.map_or(self.colors.secondary, |c| c.canvas.foreground))
            .focus_outline_width(3.)
            .styled(style)
            .press_ripple(None);
        let node = if colors.is_none() {
            node.press_state_layer_ink(self.colors.on_secondary_container)
                .state_layer_alphas(20, 26, 26)
        } else {
            node
        };
        let label_style = if item.state.selected {
            typography::LABEL_LARGE_EMPHASIZED
        } else {
            typography::LABEL_LARGE
        };
        let interaction_ink = |node: Node| {
            if colors.is_none() && !item.state.disabled && !item.state.selected {
                node.foreground_on_parent_interaction(self.colors.on_surface)
            } else {
                node
            }
        };
        let size = VectorIconSize::Dp24.dp();
        let icon = Node::new(Role::Group, "")
            .styled(centered_square(size).clip(true))
            .fill_contour(
                item.icon
                    .contour_dp(size, ink)
                    .expect("validated icon contour"),
            );
        let label = Node::new(Role::Text, "")
            .text(item.label)
            .shrink_to_fit_width()
            .styled(
                Style::default()
                    .with_text_style(label_style)
                    .foreground(ink),
            );
        let view = View::new(in_direction(node, item.direction))
            .children(
                [
                    View::new(interaction_ink(icon)).without_interaction(None),
                    View::new(interaction_ink(label)).without_interaction(None),
                ]
                .into_iter()
                .chain(
                    colors
                        .filter(|_| item.state.disabled)
                        .map(|c| disabled_cue(item.id, c.canvas.foreground)),
                ),
            )
            .on_press(item.message)
            .accessible_activation()
            .accessibility_scroll_into_view();
        if item.state.disabled {
            view
        } else {
            view.cursor(CursorStyle::Pointer)
        }
    }

    /// A full-height drawer at the logical start of the viewport.
    ///
    /// Mount it after normal page content. Remove it when the application
    /// receives `dismiss` from Close, Escape or a click on the scrim. The
    /// drawer traps focus and the runtime restores the opener's focus.
    /// The first enabled destination gets initial focus. The body scrolls
    /// separately and the arrow keys move among its enabled destinations.
    ///
    /// In addition to `id`, this reserves `{id}-layer`, `{id}-header`,
    /// `{id}-title`, `{id}-close` and `{id}-navigation`.
    ///
    /// [AndroidX navigation drawer tokens](https://android.googlesource.com/platform/frameworks/support/+/268d841a45644cadf438fc335c793869728449ec/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/NavigationDrawerTokens.kt)
    pub fn modal_navigation_drawer_with_direction<M: Clone>(
        &self,
        options: ModalNavigationDrawerOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        self.directional_drawer_panel(options, items, dismiss.clone(), 0., None)
            .modal_with_backdrop(self.directional_drawer_layer(options, 1., None), dismiss)
    }

    /// A modal drawer painted with host system colors.
    pub fn modal_navigation_drawer_with_system_colors<M: Clone>(
        &self,
        options: ModalNavigationDrawerOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.directional_drawer_panel(options, items, dismiss.clone(), 0., Some(colors))
            .modal_with_backdrop(
                self.directional_drawer_layer(options, 1., Some(colors)),
                dismiss,
            )
    }

    /// Mount a directional modal drawer with optional pointer and touch swipes.
    ///
    /// Extend the page's children with these views after ordinary content.
    /// Keep an accessible control for opening the drawer. When closed, this
    /// reserves a 24 dp gesture region at the logical start of that page.
    /// The caller can use the static builder on screens with a competing
    /// edge gesture. The closed preview is visual only. Focus and modality
    /// change when the application applies the committed result from
    /// [NavigationDrawerSwipe::advance]. A closing drag keeps the focus
    /// scope and scrim until it settles. A drag that returns to the same
    /// endpoint leaves the app's open flag and focus unchanged.
    ///
    /// Also reserves the ID formed by appending `-swipe-edge` to the drawer ID.
    pub fn swipeable_modal_navigation_drawer<M: Clone>(
        &self,
        options: ModalNavigationDrawerOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        swipe: &NavigationDrawerSwipe,
        open: bool,
        on_drag: impl Fn(HorizontalDrag) -> M + 'static,
    ) -> impl Iterator<Item = View<M>> {
        self.swipeable_drawer(options, items, dismiss, swipe, open, on_drag, None)
    }

    /// Swipeable modal drawer using host system colors.
    #[allow(clippy::too_many_arguments)]
    pub fn swipeable_modal_navigation_drawer_with_system_colors<M: Clone>(
        &self,
        options: ModalNavigationDrawerOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        swipe: &NavigationDrawerSwipe,
        open: bool,
        on_drag: impl Fn(HorizontalDrag) -> M + 'static,
        colors: SystemContrastColors,
    ) -> impl Iterator<Item = View<M>> {
        self.swipeable_drawer(options, items, dismiss, swipe, open, on_drag, Some(colors))
    }

    #[allow(clippy::too_many_arguments)]
    fn swipeable_drawer<M: Clone>(
        &self,
        options: ModalNavigationDrawerOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        swipe: &NavigationDrawerSwipe,
        open: bool,
        on_drag: impl Fn(HorizontalDrag) -> M + 'static,
        colors: Option<SystemContrastColors>,
    ) -> impl Iterator<Item = View<M>> {
        let edge = if open || swipe.is_settling() || swipe.width() == 0. {
            None
        } else {
            let mut style = Style::default()
                .fixed(start_inset(options.direction, 0., true))
                .width(Length::Px(SWIPE_EDGE));
            style.max_width = Length::Percent(1.);
            style.z_index = 999;
            Some(View::new(
                Node::new(Role::Group, "")
                    .id(format!("{}-swipe-edge", options.id))
                    .styled(style),
            ))
        };
        let progress = swipe.progress(open);
        let layer = (open || progress > 0.).then(|| {
            let panel = self.directional_drawer_panel(
                options,
                items,
                dismiss.clone(),
                -(1. - progress) * swipe.width(),
                colors,
            );
            let backdrop = self.directional_drawer_layer(options, progress, colors);
            if open {
                panel.modal_with_backdrop(backdrop, dismiss)
            } else {
                View::new(backdrop).children([panel]).visual_overlay()
            }
        });
        let (edge, layer) = match (edge, layer) {
            (Some(edge), layer) => (
                Some(edge.on_horizontal_drag(swipe.session.clone(), on_drag)),
                layer,
            ),
            (None, Some(layer)) if open && !swipe.is_settling() && swipe.width() > 0. => (
                None,
                Some(
                    layer
                        .on_horizontal_drag(swipe.session.clone(), on_drag)
                        .horizontal_drag_vertical_touch(
                            swipe.session.clone(),
                            format!("{}-navigation", options.id),
                        ),
                ),
            ),
            views => views,
        };
        [edge, layer].into_iter().flatten()
    }

    fn directional_drawer_panel<M: Clone>(
        &self,
        options: ModalNavigationDrawerOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        offset: f32,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        let id = options.id;
        let title = View::new(
            Node::new(Role::Heading, options.name)
                .id(format!("{id}-title"))
                .text(options.name)
                .shrink_to_fit_width()
                .styled(
                    Style::default()
                        .with_text_style(typography::TITLE_SMALL)
                        .foreground(
                            colors.map_or(self.colors.on_surface_variant, |c| c.canvas.foreground),
                        ),
                ),
        );
        let close = self.drawer_close_button(options, dismiss, colors);
        let header = Node::new(Role::Group, "")
            .id(format!("{id}-header"))
            .text_scaling(TextScaling::Expand)
            .styled(Style::row().align(Align::Center).padding(12.).gap(12.));
        let header = View::new(in_direction(header, options.direction)).children([close, title]);
        let navigation_id = format!("{id}-navigation");
        let navigation = View::new(
            Node::new(Role::Navigation, options.navigation_name)
                .id(navigation_id.clone())
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .height(Length::Px(0.))
                        .grow(1.)
                        .padding(12.)
                        .clip(true),
                ),
        )
        .children(items)
        .roving_first(Roving::vertical(false))
        .accessibility_scroll_pages()
        .vertical_touch_scroll();
        let mut panel_style = Style::column()
            .width(Length::Percent(1.))
            .height(Length::Percent(1.))
            .corners(shape::large_end(options.direction))
            .background(colors.map_or(self.colors.surface_container_low, |c| c.canvas.background))
            .clip(true);
        if let Some(c) = colors {
            panel_style = panel_style.border(1., c.canvas.foreground);
        }
        panel_style.max_width = Length::Px(MAX_WIDTH);
        if offset < 0. {
            panel_style = panel_style.absolute(start_inset(options.direction, offset, false));
        }
        let node = Node::new(Role::Dialog, options.name)
            .id(id)
            .styled(panel_style);
        let node = if colors.is_some() {
            node
        } else {
            node.box_shadows(self.elevation(Elevation::Level1))
        };
        View::new(node)
            .children([header, navigation])
            .modal_initial_focus_in(navigation_id)
    }

    fn drawer_close_button<M>(
        &self,
        options: ModalNavigationDrawerOptions<'_>,
        dismiss: M,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        let ink = colors.map_or(self.colors.on_surface_variant, |c| c.canvas.foreground);
        let icon = Node::new(Role::Group, "")
            .fill_contour(FillContour::new(CLOSE_ICON, ink).expect("valid close icon contour"))
            .styled(Style::row().width(Length::Px(24.)).height(Length::Px(24.)));
        let state_layer = Node::new(Role::Group, "").styled(
            centered_square(40.)
                .corners(shape::FULL)
                .state_layer(ink)
                .transition(STATE_CHANGE),
        );
        let node = Node::new(Role::Button, options.close_name)
            .id(format!("{}-close", options.id))
            .focus_color(colors.map_or(self.colors.secondary, |c| c.canvas.foreground))
            .styled(centered_square(48.).corners(shape::FULL));
        let node = if colors.is_some() {
            node.focus_outline_width(3.)
        } else {
            node
        };
        View::new(node)
            .children([View::new(state_layer)
                .children([View::new(icon)])
                .without_interaction(None)])
            .on_press(dismiss)
            .accessible_activation()
            .protect_composition_on_press()
            .cursor(CursorStyle::Pointer)
    }

    fn directional_drawer_layer(
        &self,
        options: ModalNavigationDrawerOptions<'_>,
        progress: f32,
        colors: Option<SystemContrastColors>,
    ) -> Node {
        let scrim = colors.map_or_else(|| self.navigation_drawer_scrim(), |c| c.canvas.foreground);
        let Color(red, green, blue, alpha) = scrim;
        let opacity = if colors.is_some() { 82. / 255. } else { 1. };
        let mut layer = Style::row()
            .fixed(Insets::all(0.))
            .justify(match options.direction {
                LayoutDirection::LeftToRight => Align::Start,
                LayoutDirection::RightToLeft => Align::End,
            })
            .background(Color(
                red,
                green,
                blue,
                (f32::from(alpha) * opacity * progress).round() as u8,
            ));
        layer.z_index = 1000;
        Node::new(Role::Group, "")
            .id(format!("{}-layer", options.id))
            .styled(layer)
    }

    pub(crate) fn navigation_drawer_scrim(&self) -> Color {
        // The drawer specification replaces its deprecated scrim tokens
        // with Neutral Variant tone 10 at 50%. Start from this theme's
        // neutral-variant role, including custom color schemes.
        let Color(red, green, blue, _) = self.colors.surface_variant;
        let mut neutral = Hct::new(Argb {
            alpha: 255,
            red,
            green,
            blue,
        });
        neutral.set_tone(10.);
        let argb = Argb::from(neutral);
        Color(argb.red, argb.green, argb.blue, 128)
    }
}

fn centered_square(size: f32) -> Style {
    Style::row()
        .width(Length::Px(size))
        .height(Length::Px(size))
        .align(Align::Center)
        .justify(Align::Center)
}

fn start_inset(direction: LayoutDirection, offset: f32, full_height: bool) -> Insets {
    let mut inset = Insets {
        top: Length::Px(0.),
        ..Insets::default()
    };
    if full_height {
        inset.bottom = Length::Px(0.);
    }
    match direction {
        LayoutDirection::LeftToRight => inset.left = Length::Px(offset),
        LayoutDirection::RightToLeft => inset.right = Length::Px(offset),
    }
    inset
}

fn in_direction(node: Node, direction: LayoutDirection) -> Node {
    match direction {
        LayoutDirection::LeftToRight => node,
        LayoutDirection::RightToLeft => node.reverse_row(),
    }
}

fn disabled_cue<M>(id: &str, ink: Color) -> View<M> {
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
                bottom: Length::Px(4.),
                ..Insets::default()
            })),
    )
    .children([dash(), dash(), dash()])
    .without_interaction(None)
}
