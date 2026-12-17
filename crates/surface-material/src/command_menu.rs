//! Baseline Material 3 menu for commands launched by a button.

mod motion;
mod submenu;
mod typeahead;
mod vertical;

use std::rc::Rc;

use surface::{Align, Color, Insets, Length, Node, Rect, Role, Style, TextAlignment};
use surface_app::{
    AnimationFrame, AnimationUpdate, CursorStyle, DisplayContrast, Key, Modifiers, Roving,
    SystemContrastColors, View,
};

use crate::{
    menu_layout::{place_menu, place_menu_at_point, MenuAnchor, MIN_ITEM_HEIGHT},
    shape::{self, LayoutDirection},
    typography, Density, Elevation, Theme, VectorIcon,
};
pub use motion::MenuPopupMotion;
pub use submenu::{CommandMenuRow, CommandMenuSubmenu, CommandMenuWithSubmenusOptions};
pub(crate) use typeahead::{
    make_item_focus_handler, make_item_typeahead_handler, state_for as typeahead_state_for,
    OwnedTypeaheadItem,
};
pub use typeahead::{MenuTypeahead, MenuTypeaheadItem, SharedMenuTypeahead, TYPEAHEAD_TIMEOUT_MS};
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
const DEFAULT_CONTEXT_MENU_WIDTH: f32 = 240.;

/// Configuration for a point-anchored context menu ([`Theme::menu_at_with_options`]
/// and [`Theme::command_menu_at`]).
#[derive(Clone, Copy, Debug)]
pub struct MenuAtOptions<'a> {
    /// Stable ID of the menu panel.
    pub id: &'a str,
    /// Localized accessible name of the menu.
    pub name: &'a str,
    /// Pointer coordinates `(x, y)` in logical window pixels.
    pub position: (f32, f32),
    /// Window viewport `(width, height)` for automatic edge-collision flipping
    /// (`Below ↔ Above`, `Trailing ↔ Leading`) within the 8 dp safe inset.
    /// `None` uses the viewport the runtime reported to the view being built
    /// ([`surface_app::view_viewport`]); set it to place a menu in a smaller
    /// region than the window.
    pub viewport: Option<(f32, f32)>,
    /// Preferred menu width in dp (clamped to `112..=280 dp`).
    pub preferred_width: f32,
    pub direction: LayoutDirection,
    /// Stable ID to restore focus to when the context menu closes.
    pub restore_focus_to: Option<&'a str>,
    /// Optional per-menu density override (`None` inherits `Theme.density`).
    pub density: Option<Density>,
}

impl<'a> MenuAtOptions<'a> {
    pub fn new(id: &'a str, name: &'a str, position: (f32, f32)) -> Self {
        Self {
            id,
            name,
            position,
            viewport: None,
            preferred_width: DEFAULT_CONTEXT_MENU_WIDTH,
            direction: LayoutDirection::LeftToRight,
            restore_focus_to: None,
            density: None,
        }
    }

    pub fn with_viewport(mut self, width: f32, height: f32) -> Self {
        self.viewport = Some((width, height));
        self
    }

    pub fn with_preferred_width(mut self, width: f32) -> Self {
        self.preferred_width = width;
        self
    }

    pub fn with_direction(mut self, direction: LayoutDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_restore_focus_to(mut self, target_id: &'a str) -> Self {
        self.restore_focus_to = Some(target_id);
        self
    }

    pub fn with_density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }
}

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
        let item_height = self.menu_item_height();
        let outer_padding = self.menu_outer_padding();
        let desired_height = desired_height_for(
            entries
                .iter()
                .map(|entry| entry_height_for(entry, item_height)),
            outer_padding,
            measurement,
        );
        let Some(layout) = place_menu(
            anchor,
            (options.preferred_width, desired_height),
            options.direction,
        ) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let first_enabled = entries.iter().find_map(enabled_entry_id).map(str::to_owned);
        let last_enabled = entries
            .iter()
            .rev()
            .find_map(enabled_entry_id)
            .map(str::to_owned);
        let rows = entries
            .into_iter()
            .map(|entry| self.flat_command_menu_row(entry, options.direction, forced));
        let menu = self.command_menu_panel_with_shortcuts(
            &options,
            rows,
            layout.bounds,
            forced,
            first_enabled.as_deref(),
            last_enabled.as_deref(),
        );
        scope
            .children([trigger.menu_expanded(true), menu])
            .modal_overlay_descendants(on_dismiss)
            .modal_initial_focus(first)
            .modal_focus_fallback(options.restore_focus_to.unwrap_or(options.trigger_id))
            .dismiss_modal_on_tab()
    }

    /// Build an anchored command menu with live 500 ms keyboard typeahead across
    /// all enabled items (in addition to `ArrowUp`/`ArrowDown`, `Home`/`End`, and
    /// `Escape` focus restoration).
    ///
    /// The 500 ms buffer is kept per menu ID, so it survives the rebuild that
    /// `on_typeahead_focus` causes. Use
    /// [`Self::command_menu_with_typeahead_state`] to own the buffer instead.
    pub fn command_menu_with_typeahead<'a, M: Clone + 'static>(
        &self,
        options: CommandMenuOptions<'_>,
        trigger: View<M>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        self.command_menu_typeahead_impl(
            options,
            trigger,
            entries,
            None,
            on_typeahead_focus,
            on_dismiss,
            measurement,
        )
    }

    /// [`Self::command_menu_with_typeahead`] with a caller-owned buffer.
    /// Keep `state` in the application model (or a reactive controller) so
    /// a multi-character prefix survives every rebuild.
    #[allow(clippy::too_many_arguments)]
    pub fn command_menu_with_typeahead_state<'a, M: Clone + 'static>(
        &self,
        options: CommandMenuOptions<'_>,
        trigger: View<M>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        state: &SharedMenuTypeahead,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        self.command_menu_typeahead_impl(
            options,
            trigger,
            entries,
            Some(state),
            on_typeahead_focus,
            on_dismiss,
            measurement,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn command_menu_typeahead_impl<'a, M: Clone + 'static>(
        &self,
        options: CommandMenuOptions<'_>,
        trigger: View<M>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        state: Option<&SharedMenuTypeahead>,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        let trigger = menu_trigger(trigger);
        let scope = command_menu_scope(options.id);
        let Some(anchor) = measurement.anchor.filter(|_| options.open) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let entries: Vec<_> = entries.into_iter().collect();
        let Some(first) = entries.iter().find_map(entry_id) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let item_height = self.menu_item_height();
        let outer_padding = self.menu_outer_padding();
        let desired_height = desired_height_for(
            entries
                .iter()
                .map(|entry| entry_height_for(entry, item_height)),
            outer_padding,
            measurement,
        );
        let Some(layout) = place_menu(
            anchor,
            (options.preferred_width, desired_height),
            options.direction,
        ) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let owned_items: Rc<Vec<typeahead::OwnedTypeaheadItem>> = Rc::new(
            entries
                .iter()
                .filter_map(|entry| match entry {
                    CommandMenuEntry::Item(item) => Some(typeahead::OwnedTypeaheadItem {
                        id: item.id.to_owned(),
                        label: item.label.to_owned(),
                        disabled: item.disabled,
                    }),
                    CommandMenuEntry::Separator { .. } => None,
                })
                .collect(),
        );
        let first_enabled = entries.iter().find_map(enabled_entry_id).map(str::to_owned);
        let last_enabled = entries
            .iter()
            .rev()
            .find_map(enabled_entry_id)
            .map(str::to_owned);
        let state = typeahead::state_for(options.id, state);
        let on_focus: Rc<dyn Fn(&str) -> M> = Rc::new(on_typeahead_focus);
        let rows = entries.into_iter().map(|entry| match entry {
            CommandMenuEntry::Item(item) => {
                let item_id = item.id.to_owned();
                let row = self.command_menu_item(item, options.direction, None);
                row.on_key_focus_navigation(typeahead::make_item_typeahead_handler(
                    Rc::clone(&state),
                    Rc::clone(&owned_items),
                    item_id,
                    Rc::clone(&on_focus),
                ))
            }
            CommandMenuEntry::Separator { id } => self.command_menu_separator(id, None),
        });
        let menu = self.command_menu_panel_with_shortcuts(
            &options,
            rows,
            layout.bounds,
            None,
            first_enabled.as_deref(),
            last_enabled.as_deref(),
        );
        scope
            .children([trigger.menu_expanded(true), menu])
            .modal_overlay_descendants(on_dismiss)
            .modal_initial_focus(first)
            .modal_focus_fallback(options.restore_focus_to.unwrap_or(options.trigger_id))
            .dismiss_modal_on_tab()
    }

    fn command_menu_height<M>(&self, entries: &[CommandMenuEntry<'_, M>]) -> f32 {
        let item_height = self.menu_item_height();
        2. * self.menu_outer_padding()
            + entries
                .iter()
                .map(|entry| entry_height_for(entry, item_height))
                .sum::<f32>()
    }

    /// Predict the bounds of a standalone command menu using the full trigger
    /// rectangle. Use the same theme (including any density override) as the panel.
    pub fn command_menu_layout<M>(
        &self,
        anchor: MenuAnchor,
        preferred_width: f32,
        entries: &[CommandMenuEntry<'_, M>],
        direction: LayoutDirection,
    ) -> Option<crate::MenuLayout> {
        place_menu(
            anchor,
            (preferred_width, self.command_menu_height(entries).max(1.)),
            direction,
        )
    }

    /// Build a point-anchored context menu from [`CommandMenuEntry`] items with
    /// automatic viewport edge flipping (`Below ↔ Above`, `Trailing ↔ Leading`),
    /// density scaling, `Home`/`End`, and focus restoration on dismissal.
    pub fn command_menu_at<'a, M>(
        &self,
        options: MenuAtOptions<'_>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        dismiss: M,
    ) -> View<M>
    where
        M: 'a,
    {
        let themed = self.with_density_override(options.density);
        let entries: Vec<_> = entries.into_iter().collect();
        let bounds = resolve_menu_at_bounds(&options, themed.command_menu_height(&entries));
        let first = entries
            .iter()
            .find_map(enabled_entry_id)
            .or_else(|| entries.iter().find_map(entry_id))
            .map(str::to_owned);
        let last = entries
            .iter()
            .rev()
            .find_map(enabled_entry_id)
            .map(str::to_owned);
        let owned_items: Rc<Vec<typeahead::OwnedTypeaheadItem>> = Rc::new(
            entries
                .iter()
                .filter_map(|entry| match entry {
                    CommandMenuEntry::Item(item) => Some(typeahead::OwnedTypeaheadItem {
                        id: item.id.to_owned(),
                        label: item.label.to_owned(),
                        disabled: item.disabled,
                    }),
                    CommandMenuEntry::Separator { .. } => None,
                })
                .collect(),
        );
        let state = typeahead::state_for(options.id, None);
        let rows = entries.into_iter().map(|entry| match entry {
            CommandMenuEntry::Item(item) => {
                let item_id = item.id.to_owned();
                let row = themed.command_menu_item(item, options.direction, None);
                row.on_key_focus(typeahead::make_item_focus_handler(
                    Rc::clone(&state),
                    Rc::clone(&owned_items),
                    item_id,
                ))
            }
            CommandMenuEntry::Separator { id } => themed.command_menu_separator(id, None),
        });
        let cmd_opts = CommandMenuOptions {
            id: options.id,
            label: options.name,
            trigger_id: options.restore_focus_to.unwrap_or(""),
            open: true,
            direction: options.direction,
            preferred_width: options.preferred_width,
            restore_focus_to: options.restore_focus_to,
        };
        let mut panel = themed.command_menu_panel_with_shortcuts(
            &cmd_opts,
            rows,
            bounds,
            None,
            first.as_deref(),
            last.as_deref(),
        );
        panel = panel.modal(dismiss).dismiss_modal_on_tab();
        if let Some(first_id) = first {
            panel = panel.modal_initial_focus(first_id);
        }
        if let Some(target) = options.restore_focus_to {
            panel = panel.modal_focus_fallback(target);
        }
        panel
    }

    /// Point-anchored context menu with live 500 ms keyboard typeahead across
    /// enabled items, viewport edge flipping, density scaling, and focus restoration.
    ///
    /// The 500 ms buffer is kept per menu ID, so it survives the rebuild that
    /// `on_typeahead_focus` causes. Use
    /// [`Self::command_menu_at_with_typeahead_state`] to own the buffer.
    pub fn command_menu_at_with_typeahead<'a, M: Clone + 'static>(
        &self,
        options: MenuAtOptions<'_>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        dismiss: M,
    ) -> View<M> {
        self.command_menu_at_typeahead_impl(
            options,
            None,
            entries,
            None,
            on_typeahead_focus,
            dismiss,
        )
    }

    /// [`Self::command_menu_at_with_typeahead`] with a caller-owned buffer.
    pub fn command_menu_at_with_typeahead_state<'a, M: Clone + 'static>(
        &self,
        options: MenuAtOptions<'_>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        state: &SharedMenuTypeahead,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        dismiss: M,
    ) -> View<M> {
        self.command_menu_overlay_with_typeahead_state(
            options,
            None,
            entries,
            state,
            on_typeahead_focus,
            dismiss,
        )
    }

    /// Build a standalone panel for a trigger rendered elsewhere. A measured
    /// anchor supplies both the trigger rectangle and the viewport. Until it
    /// is available, use the point and viewport from `options`.
    pub fn command_menu_overlay_with_typeahead_state<'a, M: Clone + 'static>(
        &self,
        options: MenuAtOptions<'_>,
        anchor: Option<MenuAnchor>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        state: &SharedMenuTypeahead,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        dismiss: M,
    ) -> View<M> {
        self.command_menu_at_typeahead_impl(
            options,
            anchor,
            entries,
            Some(state),
            on_typeahead_focus,
            dismiss,
        )
    }

    fn command_menu_at_typeahead_impl<'a, M: Clone + 'static>(
        &self,
        options: MenuAtOptions<'_>,
        anchor: Option<MenuAnchor>,
        entries: impl IntoIterator<Item = CommandMenuEntry<'a, M>>,
        state: Option<&SharedMenuTypeahead>,
        on_typeahead_focus: impl Fn(&str) -> M + 'static,
        dismiss: M,
    ) -> View<M> {
        let themed = self.with_density_override(options.density);
        let entries: Vec<_> = entries.into_iter().collect();
        let bounds = anchor
            .and_then(|anchor| {
                themed.command_menu_layout(
                    anchor,
                    options.preferred_width,
                    &entries,
                    options.direction,
                )
            })
            .map(|layout| layout.bounds)
            .unwrap_or_else(|| {
                resolve_menu_at_bounds(&options, themed.command_menu_height(&entries))
            });
        let owned_items: Rc<Vec<typeahead::OwnedTypeaheadItem>> = Rc::new(
            entries
                .iter()
                .filter_map(|entry| match entry {
                    CommandMenuEntry::Item(item) => Some(typeahead::OwnedTypeaheadItem {
                        id: item.id.to_owned(),
                        label: item.label.to_owned(),
                        disabled: item.disabled,
                    }),
                    CommandMenuEntry::Separator { .. } => None,
                })
                .collect(),
        );
        let first = entries
            .iter()
            .find_map(enabled_entry_id)
            .or_else(|| entries.iter().find_map(entry_id))
            .map(str::to_owned);
        let last = entries
            .iter()
            .rev()
            .find_map(enabled_entry_id)
            .map(str::to_owned);
        let state = typeahead::state_for(options.id, state);
        let on_focus: Rc<dyn Fn(&str) -> M> = Rc::new(on_typeahead_focus);
        let rows = entries.into_iter().map(|entry| match entry {
            CommandMenuEntry::Item(item) => {
                let item_id = item.id.to_owned();
                let row = themed.command_menu_item(item, options.direction, None);
                row.on_key_focus_navigation(typeahead::make_item_typeahead_handler(
                    Rc::clone(&state),
                    Rc::clone(&owned_items),
                    item_id,
                    Rc::clone(&on_focus),
                ))
            }
            CommandMenuEntry::Separator { id } => themed.command_menu_separator(id, None),
        });
        let cmd_opts = CommandMenuOptions {
            id: options.id,
            label: options.name,
            trigger_id: options.restore_focus_to.unwrap_or(""),
            open: true,
            direction: options.direction,
            preferred_width: options.preferred_width,
            restore_focus_to: options.restore_focus_to,
        };
        let mut panel = themed.command_menu_panel_with_shortcuts(
            &cmd_opts,
            rows,
            bounds,
            None,
            first.as_deref(),
            last.as_deref(),
        );
        panel = panel.modal(dismiss).dismiss_modal_on_tab();
        if let Some(first_id) = first {
            panel = panel.modal_initial_focus(first_id);
        }
        if let Some(target) = options.restore_focus_to {
            panel = panel.modal_focus_fallback(target);
        }
        panel
    }

    pub(crate) fn menu_item_height(&self) -> f32 {
        self.density.scale_height(
            surface_material_tokens::components::menu::ITEM_HEIGHT,
            surface_material_tokens::components::menu::MIN_VISUAL_HEIGHT,
        )
    }

    pub(crate) fn menu_outer_padding(&self) -> f32 {
        self.density.scale_padding(
            surface_material_tokens::components::menu::CONTAINER_PADDING_BLOCK,
            surface_material_tokens::components::menu::MIN_CONTAINER_PADDING_BLOCK,
        )
    }

    fn command_menu_panel_with_shortcuts<M>(
        &self,
        options: &CommandMenuOptions<'_>,
        rows: impl IntoIterator<Item = View<M>>,
        bounds: Rect,
        forced: Option<SystemContrastColors>,
        first_enabled: Option<&str>,
        last_enabled: Option<&str>,
    ) -> View<M> {
        let mut panel = self.command_menu_panel(options, rows, bounds, forced);
        if let Some(first) = first_enabled {
            panel = panel.focus_shortcut_within(Key::Home, Modifiers::default(), first);
        }
        if let Some(last) = last_enabled {
            panel = panel.focus_shortcut_within(Key::End, Modifiers::default(), last);
        }
        panel
    }

    fn command_menu_panel<M>(
        &self,
        options: &CommandMenuOptions<'_>,
        rows: impl IntoIterator<Item = View<M>>,
        bounds: Rect,
        forced: Option<SystemContrastColors>,
    ) -> View<M> {
        let outer_padding = self.menu_outer_padding();
        let contents = View::new(
            Node::new(Role::Group, "")
                .id(content_id(options.id))
                .styled(Style::column().width(Length::Percent(1.))),
        )
        .children(
            std::iter::once(spacer(outer_padding))
                .chain(rows)
                .chain(std::iter::once(spacer(outer_padding))),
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
        style.z_index = 1001;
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
            .padding(self.density.scale_padding(ITEM_SPACE, 8.))
            .gap(ITEM_SPACE)
            .align(Align::Center)
            .state_layer(forced.map_or(self.colors.on_surface, |c| c.canvas.foreground));
        style.min_height = self.menu_item_height();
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

fn enabled_entry_id<'a, M>(entry: &CommandMenuEntry<'a, M>) -> Option<&'a str> {
    match entry {
        CommandMenuEntry::Item(item) if !item.disabled => Some(item.id),
        _ => None,
    }
}

fn entry_height<M>(entry: &CommandMenuEntry<'_, M>) -> f32 {
    entry_height_for(entry, MIN_ITEM_HEIGHT)
}

fn entry_height_for<M>(entry: &CommandMenuEntry<'_, M>, item_height: f32) -> f32 {
    match entry {
        CommandMenuEntry::Item(_) => item_height,
        CommandMenuEntry::Separator { .. } => 2. * SEPARATOR_SPACE + SEPARATOR_HEIGHT,
    }
}

fn desired_height_for(
    rows: impl Iterator<Item = f32>,
    outer_padding: f32,
    measurement: &CommandMenuMeasurement,
) -> f32 {
    let minimum = 2. * outer_padding + rows.sum::<f32>();
    measurement.content_height.unwrap_or(0.).max(minimum)
}

/// The viewport a point-anchored menu flips within: the explicit
/// [`MenuAtOptions::viewport`], else the runtime's viewport while it builds
/// the view ([`surface_app::view_viewport`]). Reading the runtime viewport
/// makes the runtime rebuild the view when the window is resized.
pub(crate) fn menu_at_viewport(options: &MenuAtOptions<'_>) -> Option<(f32, f32)> {
    options.viewport.or_else(surface_app::view_viewport)
}

pub(crate) fn resolve_menu_at_bounds(options: &MenuAtOptions<'_>, desired_height: f32) -> Rect {
    let safe_inset = surface_material_tokens::components::menu::SAFE_VIEWPORT_INSET;
    let width = options.preferred_width.clamp(
        surface_material_tokens::components::menu::MIN_WIDTH,
        surface_material_tokens::components::menu::MAX_WIDTH,
    );
    if let Some((vw, vh)) = menu_at_viewport(options) {
        if let Some(layout) = place_menu_at_point(
            options.position,
            Rect::new(0., 0., vw, vh),
            (width, desired_height.max(1.)),
            options.direction,
        ) {
            return layout.bounds;
        }
    }
    Rect::new(
        options.position.0.max(safe_inset),
        options.position.1.max(safe_inset),
        width,
        desired_height,
    )
}

fn desired_height(rows: impl Iterator<Item = f32>, measurement: &CommandMenuMeasurement) -> f32 {
    desired_height_for(rows, OUTER_PADDING, measurement)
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
