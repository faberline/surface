use surface::{Align, Color, Insets, Length, Node, Role, Style, TextScaling, TextStyle};
use surface_app::{CursorStyle, HorizontalDrag, Roving, SystemContrastColors, View};

mod item_motion;
mod motion;
mod swipe;
pub use motion::{
    WideNavigationRailMotion, WideNavigationRailMotionFrame, WideNavigationRailMotionKind,
};
pub use swipe::WideNavigationRailSwipe;

use crate::{
    badge::badge_headroom, shape, shape::LayoutDirection, typography, vector_icon::VectorIconSize,
    BadgeBoundary, BadgeContent, BadgedAnchorOptions, Elevation, IconButtonKind,
    NavigationBarMotion, NavigationRailItem, Theme,
};

// Pinned AndroidX WideNavigationRail and NavigationRail token files use
// these endpoint measurements. The horizontal inset is the item's outer
// padding. Its indicator has separate padding around the icon and label.
const COLLAPSED_WIDTH: f32 = 96.;
const EXPANDED_MIN_WIDTH: f32 = 220.;
const EXPANDED_MAX_WIDTH: f32 = 360.;
const TOP_SPACE: f32 = 44.;
const HEADER_SPACE: f32 = 40.;
const COLLAPSED_ITEM_GAP: f32 = 4.;
const COLLAPSED_ITEM_MIN_HEIGHT: f32 = 64.;
const COLLAPSED_INDICATOR_WIDTH: f32 = 56.;
const COLLAPSED_INDICATOR_HEIGHT: f32 = 32.;
const COLLAPSED_ICON_LABEL_GAP: f32 = 4.;
const EXPANDED_ITEM_INSET: f32 = 20.;
const EXPANDED_INDICATOR_PADDING: f32 = 16.;
const EXPANDED_ICON_LABEL_GAP: f32 = 8.;
const DISABLED_INK_ALPHA: u8 = 97;
const SCRIM_ALPHA: u8 = 82;

/// The current layout of an app-controlled, nonmodal wide navigation rail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WideNavigationRailMode {
    #[default]
    Collapsed,
    Expanded,
}

/// Localized names and placement for an expanded modal wide navigation rail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalWideNavigationRailOptions<'a> {
    /// Stable ID of the dialog.
    pub id: &'a str,
    /// Visible title and accessible dialog name.
    pub name: &'a str,
    /// Accessible name of the destination group.
    pub navigation_name: &'a str,
    /// Accessible name of the Close button.
    pub close_name: &'a str,
    /// Direction of the page and destination rows.
    pub direction: LayoutDirection,
}

/// The app's collapsed layout for an animated modal wide navigation rail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ModalWideNavigationRailCollapse {
    /// Leave a 96 dp rail in the page and grow the overlay from that width.
    Retain,
    /// Slide the standalone panel off the logical start edge when closed.
    Hide {
        /// Current viewport width in logical pixels.
        viewport_width: f32,
    },
}

/// The current frame of a standalone modal rail with swipe enabled.
pub struct ModalWideNavigationRailSwipeOptions<'a> {
    /// Whether the panel owns interaction and focus.
    pub open: bool,
    /// Ordinary modal motion before a drag and after independent dismissal.
    pub frame: WideNavigationRailMotionFrame,
    /// Gesture state retained by the app across rebuilds.
    pub swipe: &'a WideNavigationRailSwipe,
}

struct AnimatedModalRail {
    open: bool,
    collapse: ModalWideNavigationRailCollapse,
    frame: WideNavigationRailMotionFrame,
    colors: Option<SystemContrastColors>,
}

struct ModalRailLayout {
    width_fraction: f32,
    hidden_fraction: f32,
    available_width: f32,
    colors: Option<SystemContrastColors>,
}

impl Theme {
    /// Build a nonmodal rail with a fixed collapsed width and a content-fit
    /// expanded width. The app controls the mode. Place the rail at the logical
    /// start of a row with the growing page content beside it.
    ///
    /// The optional header can hold the app's accessible expand button. The
    /// header is a separate Tab stop from the arrow-key destination group.
    /// This builder reserves `{id}-destinations`.
    ///
    /// [AndroidX wide navigation rail](https://github.com/androidx/androidx/blob/268d841a45644cadf438fc335c793869728449ec/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/WideNavigationRail.kt)
    pub fn wide_navigation_rail<M>(
        &self,
        id: &str,
        name: &str,
        mode: WideNavigationRailMode,
        header: Option<View<M>>,
        items: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        self.animated_wide_navigation_rail(id, name, static_rail_frame(mode), header, items)
    }

    /// Build a nonmodal rail whose contents scroll in a constrained height.
    ///
    /// Pass a finite height from the containing layout. Arrow focus reveals
    /// destinations inside the rail, and accessibility can scroll the viewport
    /// by a page. The viewport reserves `{id}-scroll`. Reuse all other IDs
    /// when switching between modes.
    pub fn scrollable_wide_navigation_rail<M>(
        &self,
        id: &str,
        name: &str,
        mode: WideNavigationRailMode,
        header: Option<View<M>>,
        items: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        self.inline_wide_navigation_rail(
            id,
            name,
            static_rail_frame(mode),
            header,
            items,
            true,
            None,
        )
    }

    /// Build the inline rail at its current motion fraction. The rail's layout
    /// width and item gap follow the transition, so a growing sibling reflows
    /// alongside it. Keep the header and destination IDs stable in both modes.
    /// Select the destination layout from the sampled fraction so changing
    /// the target alone keeps the current item geometry.
    pub fn animated_wide_navigation_rail<M>(
        &self,
        id: &str,
        name: &str,
        frame: WideNavigationRailMotionFrame,
        header: Option<View<M>>,
        items: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        self.inline_wide_navigation_rail(id, name, frame, header, items, false, None)
    }

    /// Build a scrollable wide rail using host system colors.
    pub fn scrollable_wide_navigation_rail_with_system_colors<M>(
        &self,
        id: &str,
        name: &str,
        mode: WideNavigationRailMode,
        header: Option<View<M>>,
        items: impl IntoIterator<Item = View<M>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.inline_wide_navigation_rail(
            id,
            name,
            static_rail_frame(mode),
            header,
            items,
            true,
            Some(colors),
        )
    }

    /// Build an animated inline rail using host system colors.
    pub fn animated_wide_navigation_rail_with_system_colors<M>(
        &self,
        id: &str,
        name: &str,
        frame: WideNavigationRailMotionFrame,
        header: Option<View<M>>,
        items: impl IntoIterator<Item = View<M>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.inline_wide_navigation_rail(id, name, frame, header, items, false, Some(colors))
    }

    /// Animate an inline system-color rail whose destination viewport can pan.
    pub fn animated_scrollable_wide_navigation_rail_with_system_colors<M>(
        &self,
        id: &str,
        name: &str,
        frame: WideNavigationRailMotionFrame,
        header: Option<View<M>>,
        items: impl IntoIterator<Item = View<M>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.inline_wide_navigation_rail(id, name, frame, header, items, true, Some(colors))
    }

    pub(crate) fn scaffold_wide_navigation_rail<M>(
        &self,
        id: &str,
        name: &str,
        items: impl IntoIterator<Item = View<M>>,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        self.inline_wide_navigation_rail(
            id,
            name,
            WideNavigationRailMotionFrame::default(),
            None,
            items,
            true,
            colors,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn inline_wide_navigation_rail<M>(
        &self,
        id: &str,
        name: &str,
        frame: WideNavigationRailMotionFrame,
        header: Option<View<M>>,
        items: impl IntoIterator<Item = View<M>>,
        scroll_destinations: bool,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        let progress = unit_fraction(frame.rail);
        let moving = progress > 0. && progress < 1.;
        let mut style = Style::column()
            .background(colors.map_or(self.colors.surface, |c| c.canvas.background))
            .clip(moving);
        if let Some(c) = colors {
            style = style.border(1., c.canvas.foreground);
        }
        rail_width(&mut style, progress);
        let item_gap = COLLAPSED_ITEM_GAP * (1. - progress);
        let mut destinations_style = Style::column().gap(item_gap);
        if moving {
            // Measure wrapped rows at the same width cap as the moving rail.
            destinations_style.max_width = style.max_width;
        }
        let destinations = View::new(
            Node::new(Role::Group, "")
                .id(format!("{id}-destinations"))
                .styled(destinations_style),
        )
        .children(items);
        let roving = Roving::vertical(false);
        let destinations = if scroll_destinations {
            destinations.roving_retained_layout(roving)
        } else {
            destinations.roving(roving)
        }
        .tab_through_roving_members();
        let mut children = vec![space(Style::column().height(Length::Px(TOP_SPACE)))];
        if let Some(header) = header {
            children.extend([
                header,
                space(Style::column().height(Length::Px(HEADER_SPACE))),
            ]);
        }
        children.push(destinations);
        let rail = View::new(Node::new(Role::Navigation, name).id(id).styled(style));
        if scroll_destinations {
            let viewport = View::new(
                Node::new(Role::Group, "")
                    .id(format!("{id}-scroll"))
                    .styled(Style::column().height(Length::Px(0.)).grow(1.).clip(true)),
            )
            .children(children)
            .accessibility_scroll_pages()
            .vertical_touch_scroll();
            rail.children([viewport])
        } else {
            rail.children(children)
        }
    }

    /// Build the expanded modal wide navigation rail at the logical start.
    ///
    /// Mount it after the page content while the caller's state is expanded.
    /// The caller can keep a 96 dp collapsed rail in the page or open the
    /// dialog from a separate control. Give simultaneously mounted inline
    /// and modal destinations distinct IDs. Build modal items in
    /// [WideNavigationRailMode::Expanded] with the same direction.
    ///
    /// Close, Escape and a press on the scrim send `dismiss`. Remove the
    /// modal on dismissal to restore the opener's focus. The Close header
    /// stays above the scrollable destinations. The pinned reference also
    /// animates the width and scrim and supports predictive back and a
    /// standalone swipe to dismiss. Use
    /// [Self::swipeable_modal_wide_navigation_rail] for standalone swipe.
    ///
    /// In addition to `id`, this reserves `{id}-layer`, `{id}-header`,
    /// `{id}-title`, `{id}-close` and `{id}-navigation`.
    ///
    /// [AndroidX modal wide navigation rail](https://github.com/androidx/androidx/blob/268d841a45644cadf438fc335c793869728449ec/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/WideNavigationRail.kt#L575)
    /// · [Expanded rail tokens](https://github.com/androidx/androidx/blob/268d841a45644cadf438fc335c793869728449ec/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/NavigationRailExpandedTokens.kt)
    pub fn modal_wide_navigation_rail<M: Clone>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        self.modal_wide_rail_panel(
            options,
            options.id,
            items,
            dismiss.clone(),
            ModalRailLayout {
                width_fraction: 1.,
                hidden_fraction: 0.,
                available_width: EXPANDED_MAX_WIDTH,
                colors: None,
            },
        )
        .modal_with_backdrop(
            self.navigation_modal_layer(options.id, options.direction, 1., None),
            dismiss,
        )
    }

    /// Build a modal wide rail with host system colors.
    pub fn modal_wide_navigation_rail_with_system_colors<M: Clone>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.modal_wide_rail_panel(
            options,
            options.id,
            items,
            dismiss.clone(),
            ModalRailLayout {
                width_fraction: 1.,
                hidden_fraction: 0.,
                available_width: EXPANDED_MAX_WIDTH,
                colors: Some(colors),
            },
        )
        .modal_with_backdrop(
            self.navigation_modal_layer(options.id, options.direction, 1., Some(colors)),
            dismiss,
        )
    }

    /// Build the current animated modal layer. `open` controls focus and
    /// interaction immediately. After dismissal, the remaining frame is
    /// painted without actions or accessibility until the motion ends.
    /// The app owns the collapsed rail or opener behind the layer.
    pub fn animated_modal_wide_navigation_rail<M: Clone>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        open: bool,
        collapse: ModalWideNavigationRailCollapse,
        frame: WideNavigationRailMotionFrame,
    ) -> Option<View<M>> {
        self.animated_modal_wide_rail_layer(
            options,
            items,
            dismiss,
            AnimatedModalRail {
                open,
                collapse,
                frame,
                colors: None,
            },
            |panel| panel,
        )
    }

    /// Build the current animated modal layer with host system colors.
    #[allow(clippy::too_many_arguments)]
    pub fn animated_modal_wide_navigation_rail_with_system_colors<M: Clone>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        open: bool,
        collapse: ModalWideNavigationRailCollapse,
        frame: WideNavigationRailMotionFrame,
        colors: SystemContrastColors,
    ) -> Option<View<M>> {
        self.animated_modal_wide_rail_layer(
            options,
            items,
            dismiss,
            AnimatedModalRail {
                open,
                collapse,
                frame,
                colors: Some(colors),
            },
            |panel| panel,
        )
    }

    /// Build a standalone modal rail that can be dragged toward the logical
    /// start edge. The panel and scrim follow the same gesture fraction.
    /// The panel keeps its focus scope until the app commits the release.
    ///
    /// Send the physical drag and its measured panel width to
    /// [WideNavigationRailSwipe::apply]. Use
    /// [Self::animated_modal_wide_navigation_rail] for the retained inline rail.
    pub fn swipeable_modal_wide_navigation_rail<M: Clone>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        state: ModalWideNavigationRailSwipeOptions<'_>,
        on_drag: impl Fn(HorizontalDrag, f32) -> M + 'static,
    ) -> Option<View<M>> {
        self.swipeable_modal_wide_rail(options, items, dismiss, state, on_drag, None)
    }

    /// A swipeable modal wide rail with host system colors.
    pub fn swipeable_modal_wide_navigation_rail_with_system_colors<M: Clone>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        state: ModalWideNavigationRailSwipeOptions<'_>,
        on_drag: impl Fn(HorizontalDrag, f32) -> M + 'static,
        colors: SystemContrastColors,
    ) -> Option<View<M>> {
        self.swipeable_modal_wide_rail(options, items, dismiss, state, on_drag, Some(colors))
    }

    fn swipeable_modal_wide_rail<M: Clone>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        state: ModalWideNavigationRailSwipeOptions<'_>,
        on_drag: impl Fn(HorizontalDrag, f32) -> M + 'static,
        colors: Option<SystemContrastColors>,
    ) -> Option<View<M>> {
        let ModalWideNavigationRailSwipeOptions {
            open,
            mut frame,
            swipe,
        } = state;
        let viewport_width = swipe.viewport_width();
        let progress = if open { swipe.progress() } else { None };
        let can_drag = open
            && viewport_width > 0.
            && !swipe.is_settling()
            && !swipe.is_previewing_back()
            && (unit_fraction(frame.slide) == 1. || progress.is_some());
        if let Some(progress) = progress {
            frame.slide = progress;
            frame.scrim = progress;
        }
        self.animated_modal_wide_rail_layer(
            options,
            items,
            dismiss,
            AnimatedModalRail {
                open,
                collapse: ModalWideNavigationRailCollapse::Hide { viewport_width },
                frame,
                colors,
            },
            |panel| {
                if can_drag {
                    panel
                        .on_horizontal_drag_with_bounds(
                            swipe.session.clone(),
                            move |drag, bounds| on_drag(drag, bounds.width),
                        )
                        .horizontal_drag_vertical_touch(
                            swipe.session.clone(),
                            format!("{}-navigation", options.id),
                        )
                } else {
                    panel
                }
            },
        )
    }

    fn animated_modal_wide_rail_layer<M: Clone>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        state: AnimatedModalRail,
        decorate_panel: impl FnOnce(View<M>) -> View<M>,
    ) -> Option<View<M>> {
        let AnimatedModalRail {
            open,
            collapse,
            frame,
            colors,
        } = state;
        let scrim = unit_fraction(frame.scrim);
        let (width, slide, available) = match collapse {
            ModalWideNavigationRailCollapse::Retain => {
                (unit_fraction(frame.rail), 1., EXPANDED_MAX_WIDTH)
            }
            ModalWideNavigationRailCollapse::Hide { viewport_width } => {
                let available = if viewport_width.is_finite() && viewport_width > 0. {
                    viewport_width.min(EXPANDED_MAX_WIDTH)
                } else {
                    EXPANDED_MAX_WIDTH
                };
                (1., unit_fraction(frame.slide), available)
            }
        };
        let visible = match collapse {
            ModalWideNavigationRailCollapse::Retain => width > 0.,
            ModalWideNavigationRailCollapse::Hide { .. } => slide > 0.,
        };
        if !open && !visible && scrim == 0. {
            return None;
        }
        let closing_id;
        let panel_id = if open {
            options.id
        } else {
            closing_id = format!("{}-closing", options.id);
            &closing_id
        };
        let panel = decorate_panel(self.modal_wide_rail_panel(
            options,
            panel_id,
            items,
            dismiss.clone(),
            ModalRailLayout {
                width_fraction: width,
                hidden_fraction: 1. - slide,
                available_width: available,
                colors,
            },
        ));
        let backdrop = self.navigation_modal_layer(panel_id, options.direction, scrim, colors);
        Some(if open {
            panel.modal_with_backdrop(backdrop, dismiss)
        } else {
            View::new(backdrop).children([panel]).visual_overlay()
        })
    }

    fn modal_wide_rail_panel<M>(
        &self,
        options: ModalWideNavigationRailOptions<'_>,
        panel_id: &str,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
        layout: ModalRailLayout,
    ) -> View<M> {
        let header = self.navigation_modal_header(
            panel_id,
            options.name,
            options.close_name,
            options.direction,
            dismiss,
            layout.colors,
        );
        // Retiring the focus scope keeps the same destination scroll position.
        let navigation = View::new(
            Node::new(Role::Navigation, options.navigation_name)
                .id(format!("{}-navigation", options.id))
                .styled(Style::column().height(Length::Px(0.)).grow(1.).clip(true)),
        )
        .children(items.into_iter().map(View::accessibility_scroll_into_view))
        .roving(Roving::vertical(false))
        .tab_through_roving_members()
        .accessibility_scroll_pages()
        .vertical_touch_scroll();
        let mut style = Style::column()
            .height(Length::Percent(1.))
            .corners(shape::large_end(options.direction))
            .background(
                layout
                    .colors
                    .map_or(self.colors.surface_container, |c| c.canvas.background),
            )
            .clip(true);
        if let Some(c) = layout.colors {
            style = style.border(1., c.canvas.foreground);
        }
        rail_width(&mut style, layout.width_fraction);
        style.min_width = style.min_width.min(layout.available_width);
        if let Length::Px(maximum) = style.max_width {
            style.max_width = Length::Px(maximum.min(layout.available_width));
        }
        let offset = match options.direction {
            LayoutDirection::LeftToRight => -layout.hidden_fraction,
            LayoutDirection::RightToLeft => layout.hidden_fraction,
        };
        // Keep the token spacing on tall panels and give the destinations
        // more room when the header takes up a short panel.
        let inset = |max_height| {
            let mut style = Style::column().height(Length::Percent(0.1));
            style.max_height = Length::Px(max_height);
            space(style)
        };
        let node = Node::new(Role::Dialog, options.name)
            .id(panel_id)
            .slide_horizontally(offset)
            .shrink_to_fit_width()
            .styled(style);
        let node = if layout.colors.is_some() {
            node
        } else {
            node.box_shadows(self.elevation(Elevation::Level2))
        };
        View::new(node).children([inset(TOP_SPACE), header, inset(HEADER_SPACE), navigation])
    }

    fn navigation_modal_header<M>(
        &self,
        id: &str,
        name: &str,
        close_name: &str,
        direction: LayoutDirection,
        dismiss: M,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        let title = View::new(
            Node::new(Role::Heading, name)
                .id(format!("{id}-title"))
                .text(name)
                .shrink_to_fit_width()
                .styled(
                    Style::default()
                        .with_text_style(typography::TITLE_SMALL)
                        .foreground(
                            colors.map_or(self.colors.on_surface_variant, |c| c.canvas.foreground),
                        ),
                ),
        );
        let close = if let Some(c) = colors {
            let node = Node::new(Role::Button, close_name)
                .id(format!("{id}-close"))
                .focus_color(c.canvas.foreground)
                .focus_outline_width(3.)
                .styled(
                    Style::row()
                        .align(Align::Center)
                        .justify(Align::Center)
                        .width(Length::Px(48.))
                        .height(Length::Px(48.))
                        .corners(shape::FULL)
                        .state_layer(c.canvas.foreground),
                );
            View::new(node)
                .children([View::new(
                    Node::new(Role::Text, "")
                        .text("×")
                        .text_scaling(TextScaling::Fixed)
                        .styled(
                            Style::default()
                                .font_size(24.)
                                .foreground(c.canvas.foreground),
                        ),
                )
                .without_interaction(None)])
                .on_press(dismiss)
                .suppress_repeated_activation()
                .accessible_activation()
                .protect_composition_on_press()
                .cursor(CursorStyle::Pointer)
        } else {
            self.icon_button_with_text_scaling(
                &format!("{id}-close"),
                close_name,
                ("×", TextScaling::Fixed),
                IconButtonKind::Standard,
                None,
                false,
                dismiss,
            )
            .accessible_activation()
            .protect_composition_on_press()
        };
        let header = Node::new(Role::Group, "")
            .id(format!("{id}-header"))
            .text_scaling(TextScaling::Expand)
            .styled(Style::row().align(Align::Center).padding(12.).gap(12.));
        View::new(in_direction(header, direction)).children([close, title])
    }

    fn navigation_modal_layer(
        &self,
        id: &str,
        direction: LayoutDirection,
        progress: f32,
        colors: Option<SystemContrastColors>,
    ) -> Node {
        let Color(red, green, blue, alpha) =
            colors.map_or(self.colors.scrim, |c| c.canvas.foreground);
        let mut layer = Style::row()
            .fixed(Insets::all(0.))
            .justify(match direction {
                LayoutDirection::LeftToRight => Align::Start,
                LayoutDirection::RightToLeft => Align::End,
            })
            .background(Color(
                red,
                green,
                blue,
                (f32::from(SCRIM_ALPHA) * f32::from(alpha) / 255. * progress).round() as u8,
            ));
        layer.z_index = 1000;
        Node::new(Role::Group, "")
            .id(format!("{id}-layer"))
            .styled(layer)
    }

    /// Build a wide rail destination with a localizable accessible name.
    /// Use the rail's mode and the page's direction. Reuse the same item ID
    /// in both modes so focus follows the destination across the rebuild.
    pub fn wide_navigation_rail_item_with_icon<M>(
        &self,
        mode: WideNavigationRailMode,
        direction: LayoutDirection,
        item: NavigationRailItem<'_, M>,
    ) -> View<M> {
        self.wide_navigation_rail_item(mode, direction, item, None, None, None)
    }

    /// Build a wide rail destination with a decorative badge on its icon.
    ///
    /// Keep the complete localized status in `item.accessible_name`. The
    /// caller owns badge visibility and clears it when the status is read.
    /// Collapsed destinations reserve space for scaled badge text even when
    /// the badge is hidden. Use this builder consistently for a destination
    /// so acknowledging its badge keeps the same hit target.
    pub fn wide_navigation_rail_item_with_badge<M>(
        &self,
        mode: WideNavigationRailMode,
        direction: LayoutDirection,
        item: NavigationRailItem<'_, M>,
        badge: BadgeContent<'_>,
    ) -> View<M> {
        self.wide_navigation_rail_item(mode, direction, item, Some(badge), None, None)
    }

    /// Build a destination with host system colors and an optional badge.
    pub fn wide_navigation_rail_item_with_system_colors<M>(
        &self,
        mode: WideNavigationRailMode,
        direction: LayoutDirection,
        item: NavigationRailItem<'_, M>,
        badge: Option<BadgeContent<'_>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.wide_navigation_rail_item(mode, direction, item, badge, Some(colors), None)
    }

    pub(crate) fn wide_navigation_rail_item<M>(
        &self,
        mode: WideNavigationRailMode,
        direction: LayoutDirection,
        item: NavigationRailItem<'_, M>,
        badge: Option<BadgeContent<'_>>,
        colors: Option<SystemContrastColors>,
        motion: Option<&NavigationBarMotion>,
    ) -> View<M> {
        let ItemAppearance {
            owner,
            indicator,
            mut indicator_style,
            ink,
            compact_ink,
            focus_ink,
        } = self.wide_rail_item_appearance_with_colors(&item, colors);
        let target = format!("{}-indicator", item.id);
        let indicator = indicator.id(&target);
        let lane = SelectionFill::take(&mut indicator_style, &item, colors, motion)
            .map(|fill| fill.absolute_view(item.id, direction));
        let owner = rail_press_target(owner, target, item.id, motion.is_some());
        let focus = rail_focus_outline(focus_ink, Style::default().absolute(Insets::all(0.)));
        let label_ink = match mode {
            WideNavigationRailMode::Collapsed => compact_ink,
            WideNavigationRailMode::Expanded => ink,
        };
        let icon = item.icon.view(VectorIconSize::Dp24, ink);
        let badge_theme = colors.filter(|_| badge.is_some()).map(|c| {
            let mut theme = *self;
            let pair = if item.state.selected {
                c.highlight
            } else {
                c.canvas
            };
            theme.colors.error = pair.foreground;
            theme.colors.on_error = pair.background;
            theme
        });
        let badge_theme = badge_theme.as_ref().unwrap_or(self);
        let icon = match (mode, badge) {
            (_, None | Some(BadgeContent::Hidden)) => icon,
            (WideNavigationRailMode::Collapsed, Some(content)) => badge_theme
                .navigation_badged_anchor(
                    icon,
                    content,
                    BadgedAnchorOptions {
                        direction,
                        ..Default::default()
                    },
                    Some((item.id, BadgeBoundary::Owner)),
                ),
            (WideNavigationRailMode::Expanded, Some(content)) => badge_theme
                .wide_rail_badged_anchor(
                    icon,
                    content,
                    direction,
                    item.id,
                    EXPANDED_ICON_LABEL_GAP,
                ),
        };
        let view = match mode {
            WideNavigationRailMode::Collapsed => {
                let badge_aware = badge.is_some();
                let mut row_style = Style::column()
                    .align(Align::Center)
                    .justify(Align::Center)
                    .gap(if badge_aware {
                        0.
                    } else {
                        COLLAPSED_ICON_LABEL_GAP
                    });
                row_style.min_height = COLLAPSED_ITEM_MIN_HEIGHT;
                let indicator = View::new(
                    indicator.styled(
                        indicator_style
                            .justify(Align::Center)
                            .width(Length::Px(COLLAPSED_INDICATOR_WIDTH))
                            .height(Length::Px(COLLAPSED_INDICATOR_HEIGHT)),
                    ),
                )
                .children(
                    lane.into_iter().chain([icon]).chain(
                        colors
                            .filter(|_| item.state.disabled)
                            .map(|c| rail_disabled_cue(item.id, c.canvas.foreground)),
                    ),
                )
                .without_interaction(None);
                let label = label(
                    item.label,
                    typography::LABEL_MEDIUM,
                    label_ink,
                    Length::Auto,
                );
                let view = View::new(owner.styled(row_style));
                if badge_aware {
                    let art_top_inset =
                        (COLLAPSED_INDICATOR_HEIGHT - VectorIconSize::Dp24.dp()) / 2.;
                    let headroom = badge_headroom(art_top_inset);
                    let gap = space(Style::column().height(Length::Px(COLLAPSED_ICON_LABEL_GAP)));
                    view.children([headroom, indicator, gap, label, focus])
                } else {
                    view.children([indicator, label, focus])
                }
            }
            WideNavigationRailMode::Expanded => {
                let label_width = EXPANDED_MAX_WIDTH
                    - 2. * (EXPANDED_ITEM_INSET + EXPANDED_INDICATOR_PADDING)
                    - VectorIconSize::Dp24.dp()
                    - EXPANDED_ICON_LABEL_GAP;
                let indicator = View::new(in_direction(
                    indicator.shrink_to_fit_width().styled(
                        indicator_style
                            .gap(EXPANDED_ICON_LABEL_GAP)
                            .padding(EXPANDED_INDICATOR_PADDING),
                    ),
                    direction,
                ))
                .children(
                    lane.into_iter()
                        .chain([
                            icon,
                            label(
                                item.label,
                                typography::LABEL_LARGE,
                                label_ink,
                                Length::Px(label_width),
                            ),
                        ])
                        .chain(
                            colors
                                .filter(|_| item.state.disabled)
                                .map(|c| rail_disabled_cue(item.id, c.canvas.foreground)),
                        ),
                )
                .without_interaction(None);
                let inset = || space(Style::row().width(Length::Px(EXPANDED_ITEM_INSET)));
                let owner =
                    in_direction(owner.styled(Style::row().align(Align::Center)), direction);
                View::new(owner).children([inset(), indicator, inset(), focus])
            }
        }
        .on_press(item.message)
        .suppress_repeated_activation()
        .accessible_activation();
        if item.state.disabled {
            view
        } else {
            view.cursor(CursorStyle::Pointer)
        }
    }

    fn wide_rail_item_appearance_with_colors<M>(
        &self,
        item: &NavigationRailItem<'_, M>,
        colors: Option<SystemContrastColors>,
    ) -> ItemAppearance {
        let (ink, compact_ink) = if item.state.disabled {
            let Color(r, g, b, _) = self.colors.on_surface_variant;
            let disabled = Color(r, g, b, DISABLED_INK_ALPHA);
            (disabled, disabled)
        } else if item.state.selected {
            (self.colors.on_secondary_container, self.colors.secondary)
        } else {
            (
                self.colors.on_surface_variant,
                self.colors.on_surface_variant,
            )
        };
        let (ink, compact_ink) = colors.map_or((ink, compact_ink), |c| {
            if item.state.disabled {
                let ink = c.disabled_text.unwrap_or(c.canvas.foreground);
                (ink, ink)
            } else if item.state.selected {
                (c.highlight.foreground, c.canvas.foreground)
            } else {
                (c.canvas.foreground, c.canvas.foreground)
            }
        });
        let fill = if item.state.selected {
            colors.map_or(self.colors.secondary_container, |c| c.highlight.background)
        } else {
            Color::TRANSPARENT
        };
        let indicator = Node::new(Role::Group, "")
            .keyboard_focus_only()
            .state_layer_alphas(20, 26, 26);
        let indicator_style = Style::row()
            .align(Align::Center)
            .corners(shape::FULL)
            .background(fill)
            .state_layer(colors.map_or(self.colors.on_secondary_container, |c| {
                if item.state.selected {
                    c.highlight.foreground
                } else {
                    c.canvas.foreground
                }
            }));
        let owner = Node::new(Role::Button, item.name())
            .id(item.id)
            .selected(item.state.selected)
            .current_page(item.state.selected)
            .disabled(item.state.disabled)
            .focus_color(Color::TRANSPARENT);
        ItemAppearance {
            owner,
            indicator,
            indicator_style,
            ink,
            compact_ink,
            focus_ink: colors.map_or(self.colors.secondary, |c| c.canvas.foreground),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct SelectionFill {
    progress: f32,
    color: Color,
}

impl SelectionFill {
    fn take<M>(
        style: &mut Style,
        item: &NavigationRailItem<'_, M>,
        colors: Option<SystemContrastColors>,
        motion: Option<&NavigationBarMotion>,
    ) -> Option<Self> {
        let motion = motion?;
        let color = std::mem::replace(&mut style.background, Color::TRANSPARENT);
        // The host's HighlightText must always sit on Highlight.
        let progress = if colors.is_some() && item.state.selected {
            1.
        } else {
            unit_fraction(motion.progress_for(item.id, item.state.selected))
        };
        Some(Self { progress, color })
    }

    fn starting_offset(self, width: f32) -> f32 {
        // The icon center is 28 dp into the pill in both rail modes.
        let center = EXPANDED_INDICATOR_PADDING + VectorIconSize::Dp24.dp() / 2.;
        center.min(width) * (1. - self.progress)
    }

    fn absolute_view<M>(self, id: &str, direction: LayoutDirection) -> View<M> {
        let start = Length::Px(self.starting_offset(f32::INFINITY));
        let mut inset = Insets {
            top: Length::Px(0.),
            ..Insets::default()
        };
        match direction {
            LayoutDirection::LeftToRight => inset.left = start,
            LayoutDirection::RightToLeft => inset.right = start,
        }
        self.view(
            id,
            Style::default()
                .width(Length::Percent(self.progress))
                .height(Length::Percent(1.))
                .absolute(inset),
        )
    }

    fn view<M>(self, id: &str, style: Style) -> View<M> {
        View::new(
            Node::new(Role::Group, "")
                .id(format!("{id}-indicator-fill"))
                .styled(style.corners(shape::FULL).background(self.color)),
        )
        .without_interaction(None)
    }
}

fn rail_press_target(owner: Node, target: String, item: &str, animated: bool) -> Node {
    if animated {
        owner.press_ripple_to_after(target, format!("{item}-indicator-fill"))
    } else {
        owner.press_ripple_to(target)
    }
}

pub(crate) fn rail_focus_outline<M>(ink: Color, mut style: Style) -> View<M> {
    // Draw after the pill, which touches the top and bottom of some items.
    style.z_index = 2;
    View::new(
        Node::new(Role::Group, "")
            .focus_outline_from_parent()
            .keyboard_focus_only()
            .focus_color(ink)
            .focus_outline_width(3.)
            .styled(style),
    )
    .without_interaction(None)
}

struct ItemAppearance {
    owner: Node,
    indicator: Node,
    indicator_style: Style,
    ink: Color,
    compact_ink: Color,
    focus_ink: Color,
}

fn static_rail_frame(mode: WideNavigationRailMode) -> WideNavigationRailMotionFrame {
    WideNavigationRailMotionFrame {
        rail: match mode {
            WideNavigationRailMode::Collapsed => 0.,
            WideNavigationRailMode::Expanded => 1.,
        },
        ..WideNavigationRailMotionFrame::default()
    }
}

fn unit_fraction(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0., 1.)
    } else {
        0.
    }
}

fn rail_width(style: &mut Style, progress: f32) {
    if progress == 0. {
        style.width = Length::Px(COLLAPSED_WIDTH);
    } else {
        style.min_width = COLLAPSED_WIDTH + (EXPANDED_MIN_WIDTH - COLLAPSED_WIDTH) * progress;
        style.max_width =
            Length::Px(COLLAPSED_WIDTH + (EXPANDED_MAX_WIDTH - COLLAPSED_WIDTH) * progress);
    }
}

fn space<M>(style: Style) -> View<M> {
    View::new(Node::new(Role::Group, "").styled(style)).without_interaction(None)
}

fn label<M>(text: &str, typography: TextStyle, ink: Color, max_width: Length) -> View<M> {
    let mut style = Style::default().with_text_style(typography).foreground(ink);
    // Bound expanded text during the intrinsic pass. The fixed collapsed rail
    // already supplies its width when measuring the label.
    style.max_width = max_width;
    View::new(
        Node::new(Role::Text, "")
            .text(text)
            .shrink_to_fit_width()
            .styled(style),
    )
    .without_interaction(None)
}

fn in_direction(node: Node, direction: LayoutDirection) -> Node {
    match direction {
        LayoutDirection::LeftToRight => node,
        LayoutDirection::RightToLeft => node.reverse_row(),
    }
}

pub(crate) fn rail_disabled_cue<M>(id: &str, ink: Color) -> View<M> {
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
