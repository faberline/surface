//! Baseline Material 3 menu for commands launched by a button.

mod motion;
mod submenu;
mod vertical;

use surface::{Align, Color, Insets, Length, Node, Rect, Role, Style, TextAlignment};
use surface_app::{
    AnimationFrame, AnimationUpdate, CursorStyle, DisplayContrast, Roving, SystemContrastColors,
    View,
};

use crate::{
    menu_layout::{place_menu, MenuAnchor, MIN_ITEM_HEIGHT},
    shape::{self, LayoutDirection},
    typography, Elevation, Theme, VectorIcon,
};
pub use motion::MenuPopupMotion;
pub use submenu::{CommandMenuRow, CommandMenuSubmenu, CommandMenuWithSubmenusOptions};
pub use vertical::{
    VerticalChoiceMenuAppearance, VerticalChoiceMenuGroup, VerticalCommandMenuGroup,
    VerticalDetailMenuAppearance, VerticalMenuDetailGroup, VerticalMenuDetailItem,
    VerticalMenuGroupBoundary, VerticalMenuPalette, VerticalMenuSelection, VerticalMenuSubmenu,
    VerticalMenuSubmenusOptions, VerticalMenuTrailing,
};

const OUTER_PADDING: f32 = 8.;
const ITEM_SPACE: f32 = 12.;
const ICON_SIZE: f32 = 24.;
const SEPARATOR_HEIGHT: f32 = 1.;
const SEPARATOR_SPACE: f32 = 8.;

/// The stable identities, measured width and controlled state of a button menu.
pub struct CommandMenuOptions<'a> {
    /// Stable ID of the named menu panel.
    pub id: &'a str,
    /// Localized accessible name of the menu.
    pub label: &'a str,
    /// Stable ID already assigned to the caller's trigger button.
    pub trigger_id: &'a str,
    pub open: bool,
    pub direction: LayoutDirection,
    /// Preferred width, normally between 112 and 280 dp.
    pub preferred_width: f32,
    /// Alternate control to focus if the invoking control goes away.
    pub restore_focus_to: Option<&'a str>,
}

/// One command or a passive, semantic separator between command groups.
pub enum CommandMenuEntry<'a, M> {
    Item(CommandMenuItem<'a, M>),
    Separator { id: &'a str },
}

/// The row's label also names its single accessible action. Icons are passive.
pub struct CommandMenuItem<'a, M> {
    pub id: &'a str,
    pub label: &'a str,
    pub leading_icon: Option<VectorIcon>,
    pub trailing_icon: Option<VectorIcon>,
    pub disabled: bool,
    pub on_press: M,
}

/// Retain one measurement value per menu in the application.
#[derive(Default, Clone, Copy, PartialEq)]
pub struct CommandMenuMeasurement {
    anchor: Option<MenuAnchor>,
    content_height: Option<f32>,
    vertical: Option<vertical::VerticalMenuGeometry>,
}

impl CommandMenuMeasurement {
    /// Read the clipped trigger bounds and the full laid out menu contents.
    /// Use the result from the application's frame callback so the first
    /// valid measurement and later changes can update the popup placement.
    pub fn advance(
        &mut self,
        menu_id: &str,
        trigger_id: &str,
        frame: &AnimationFrame<'_>,
    ) -> AnimationUpdate {
        let previous = *self;
        if let Some(layout) = frame.layout {
            self.anchor = MenuAnchor::from_frame(frame, trigger_id);
            self.content_height = frame
                .dom
                .by_id(&content_id(menu_id))
                .and_then(|id| layout.nodes.get(id.index()))
                .map(|node| node.bounds.height)
                .filter(|height| height.is_finite() && *height > 0.);
            self.vertical = vertical::VerticalMenuGeometry::measure(menu_id, frame.dom, layout);
        }
        let changed = previous != *self;
        AnimationUpdate {
            rebuild: changed,
            request_next: changed
                || (frame.layout.is_none() && frame.dom.by_id(trigger_id).is_some()),
        }
    }

    /// The visible portion of the trigger and its viewport, if measured.
    pub fn anchor(&self) -> Option<MenuAnchor> {
        self.anchor
    }

    /// Natural height before the viewport clips the currently mounted panel.
    pub fn content_height(&self) -> Option<f32> {
        self.content_height
    }
}

impl Theme {
    /// Build an anchored, scrollable command menu next to a caller-authored
    /// button. The returned group occupies the button's slot in the layout.
    /// The application changes `open` when the button, dismissal or command
    /// sends a message. This builder exposes the trigger as expanded only
    /// after it has a visible anchor and there is at least one command.
    ///
    /// [Material 3 menu specifications](https://m3.material.io/components/menus/specs)
    pub fn command_menu<'a, M>(
        &self,
        options: CommandMenuOptions<'_>,
        trigger: View<M>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M>
    where
        M: 'a,
    {
        self.command_menu_with_display_contrast(
            options,
            DisplayContrast::Normal,
            trigger,
            entries,
            on_dismiss,
            measurement,
        )
    }

    /// Build a Baseline menu using host system colors when forced colors are active.
    /// The caller supplies a trigger styled for the same display contrast.
    pub fn command_menu_with_display_contrast<'a, M>(
        &self,
        options: CommandMenuOptions<'_>,
        contrast: DisplayContrast,
        trigger: View<M>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M>
    where
        M: 'a,
    {
        let forced = forced_colors(contrast);
        let trigger = menu_trigger(trigger);
        let scope = command_menu_scope(options.id);
        let Some(anchor) = measurement.anchor.filter(|_| options.open) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let entries: Vec<_> = entries.into_iter().collect();
        let first = entries.iter().find_map(entry_id);
        let Some(first) = first else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let desired_height = desired_height(entries.iter().map(entry_height), measurement);
        let Some(layout) = place_menu(
            anchor,
            (options.preferred_width, desired_height),
            options.direction,
        ) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let rows = entries
            .into_iter()
            .map(|entry| self.flat_command_menu_row(entry, options.direction, forced));
        let menu = self.command_menu_panel(&options, rows, layout.bounds, forced);
        scope
            .children([trigger.menu_expanded(true), menu])
            .modal_overlay_descendants(on_dismiss)
            .modal_initial_focus(first)
            .modal_focus_fallback(options.restore_focus_to.unwrap_or(options.trigger_id))
            .dismiss_modal_on_tab()
    }

    fn command_menu_panel<M>(
        &self,
        options: &CommandMenuOptions<'_>,
        rows: impl IntoIterator<Item = View<M>>,
        bounds: Rect,
        forced: Option<SystemContrastColors>,
    ) -> View<M> {
        let contents = View::new(
            Node::new(Role::Group, "")
                .id(content_id(options.id))
                .styled(Style::column().width(Length::Percent(1.))),
        )
        .children(
            std::iter::once(spacer(OUTER_PADDING))
                .chain(rows)
                .chain(std::iter::once(spacer(OUTER_PADDING))),
        );
        let mut style = Style::column()
            .width(Length::Px(bounds.width))
            .height(Length::Px(bounds.height))
            .fixed(Insets {
                left: Length::Px(bounds.x),
                top: Length::Px(bounds.y),
                ..Insets::default()
            })
            .clip(true)
            .background(forced.map_or(self.colors.surface_container, |c| c.canvas.background))
            .corners(shape::EXTRA_SMALL);
        if let Some(c) = forced {
            style = style.border(2., c.canvas.foreground);
        }
        View::new(
            Node::new(Role::Menu, options.label)
                .id(options.id)
                .styled(style)
                .box_shadows(self.elevation(Elevation::Level2)),
        )
        .children([contents])
        .roving(Roving::vertical(false))
        .menu_keyboard_navigation()
        .vertical_touch_scroll()
        .accessibility_scroll_pages()
    }

    fn flat_command_menu_row<M>(
        &self,
        entry: CommandMenuEntry<'_, M>,
        direction: LayoutDirection,
        forced: Option<SystemContrastColors>,
    ) -> View<M> {
        match entry {
            CommandMenuEntry::Item(item) => self.command_menu_item(item, direction, forced),
            CommandMenuEntry::Separator { id } => self.command_menu_separator(id, forced),
        }
    }

    fn command_menu_item<M>(
        &self,
        item: CommandMenuItem<'_, M>,
        direction: LayoutDirection,
        forced: Option<SystemContrastColors>,
    ) -> View<M> {
        let row = self.command_menu_item_view(&item, direction, None, forced);
        bind_command_item(row, item.disabled, item.on_press)
    }

    fn command_menu_item_view<M>(
        &self,
        item: &CommandMenuItem<'_, M>,
        direction: LayoutDirection,
        submenu_expanded: Option<bool>,
        forced: Option<SystemContrastColors>,
    ) -> View<M> {
        let label_ink = forced.map_or(self.colors.on_surface, |c| c.canvas.foreground);
        let (label_ink, icon_ink) = if item.disabled {
            let Color(r, g, b, _) = label_ink;
            let ink = forced
                .and_then(|c| c.disabled_text)
                .unwrap_or(Color(r, g, b, 97));
            (ink, ink)
        } else {
            (
                label_ink,
                forced.map_or(self.colors.on_surface_variant, |c| c.canvas.foreground),
            )
        };
        let mut style = Style::row()
            .width(Length::Percent(1.))
            .padding(ITEM_SPACE)
            .gap(ITEM_SPACE)
            .align(Align::Center)
            .state_layer(forced.map_or(self.colors.on_surface, |c| c.canvas.foreground));
        style.min_height = MIN_ITEM_HEIGHT;
        let control = Node::new(Role::MenuItem, item.label)
            .id(item.id)
            .disabled(item.disabled)
            .focus_color(forced.map_or(self.colors.secondary, |c| c.canvas.foreground))
            .focus_outline_width(3.)
            .focus_outline_radius(12.)
            .state_layer_alphas(20, 26, 26)
            .keyboard_focus_only()
            .mouse_hover_only()
            .styled(style);
        let control = if item.disabled {
            control
        } else {
            control.press_ripple(None)
        };
        let control = if let Some(expanded) = submenu_expanded {
            control.submenu_expanded(expanded)
        } else {
            control
        };
        let (control, alignment) = match direction {
            LayoutDirection::LeftToRight => (control, TextAlignment::Left),
            LayoutDirection::RightToLeft => (control.reverse_row(), TextAlignment::Right),
        };
        let text = View::new(
            Node::new(Role::Text, "")
                .id(format!("{}-label", item.id))
                .text(item.label)
                .text_alignment(alignment)
                .shrink_to_fit_width()
                .styled(
                    Style::column()
                        .grow(1.)
                        .with_text_style(typography::BODY_LARGE)
                        .foreground(label_ink),
                ),
        )
        .without_interaction(None);
        let leading = item.leading_icon.as_ref().map(|icon| {
            icon_view(
                format!("{}-leading", item.id),
                icon,
                icon_ink,
                ICON_SIZE,
                None,
            )
        });
        let trailing = if submenu_expanded.is_some() {
            Some(submenu::chevron(item.id, direction, icon_ink, None))
        } else {
            item.trailing_icon.as_ref().map(|icon| {
                icon_view(
                    format!("{}-trailing", item.id),
                    icon,
                    icon_ink,
                    ICON_SIZE,
                    None,
                )
            })
        };
        View::new(control)
            .children(leading.into_iter().chain([text]).chain(trailing))
            .accessibility_scroll_into_view()
    }

    fn command_menu_separator<M>(&self, id: &str, forced: Option<SystemContrastColors>) -> View<M> {
        let line = View::new(
            Node::new(Role::Separator, "").id(id).styled(
                Style::column()
                    .height(Length::Px(SEPARATOR_HEIGHT))
                    .background(
                        forced.map_or(self.colors.outline_variant, |c| c.canvas.foreground),
                    ),
            ),
        );
        View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .height(Length::Px(2. * SEPARATOR_SPACE + SEPARATOR_HEIGHT))
                    .justify(Align::Center),
            ),
        )
        .children([line])
    }
}

fn forced_colors(contrast: DisplayContrast) -> Option<SystemContrastColors> {
    if let DisplayContrast::Forced(colors) = contrast {
        Some(colors)
    } else {
        None
    }
}

fn menu_trigger<M>(trigger: View<M>) -> View<M> {
    trigger
        .menu_keyboard_navigation()
        .press_layer_while_menu_open()
}

fn command_menu_scope<M>(menu_id: &str) -> View<M> {
    View::new(
        Node::new(Role::Group, "")
            .id(format!("{menu_id}-scope"))
            .menu_panel_corner_scope()
            .styled(Style::column()),
    )
}

fn entry_id<'a, M>(entry: &CommandMenuEntry<'a, M>) -> Option<&'a str> {
    match entry {
        CommandMenuEntry::Item(item) => Some(item.id),
        CommandMenuEntry::Separator { .. } => None,
    }
}

fn entry_height<M>(entry: &CommandMenuEntry<'_, M>) -> f32 {
    match entry {
        CommandMenuEntry::Item(_) => MIN_ITEM_HEIGHT,
        CommandMenuEntry::Separator { .. } => 2. * SEPARATOR_SPACE + SEPARATOR_HEIGHT,
    }
}

fn desired_height(rows: impl Iterator<Item = f32>, measurement: &CommandMenuMeasurement) -> f32 {
    let minimum = 2. * OUTER_PADDING + rows.sum::<f32>();
    measurement.content_height.unwrap_or(0.).max(minimum)
}

fn bind_command_item<M>(view: View<M>, disabled: bool, on_press: M) -> View<M> {
    if disabled {
        view.focus_disabled_menu_item()
    } else {
        view.on_press(on_press)
            .accessible_activation()
            .suppress_repeated_activation()
            .cursor(CursorStyle::Pointer)
    }
}

fn content_id(menu_id: &str) -> String {
    format!("{menu_id}-content")
}

fn spacer<M>(height: f32) -> View<M> {
    View::new(Node::new(Role::Group, "").styled(Style::column().height(Length::Px(height))))
}

fn icon_view<M>(
    id: String,
    icon: &VectorIcon,
    ink: Color,
    size: f32,
    active_ink: Option<Color>,
) -> View<M> {
    menu_icon(
        Node::new(Role::Group, "")
            .id(id)
            .styled(
                Style::column()
                    .width(Length::Px(size))
                    .height(Length::Px(size)),
            )
            .fill_contour(icon.contour_dp(size, ink).expect("validated icon contour")),
        active_ink,
    )
}

fn menu_icon<M>(node: Node, active_ink: Option<Color>) -> View<M> {
    let node = if let Some(ink) = active_ink {
        node.keyboard_focus_only()
            .mouse_hover_only()
            .foreground_on_ancestor_interaction(ink)
    } else {
        node
    };
    View::new(node).without_interaction(None)
}
