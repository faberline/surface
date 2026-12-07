//! Grouped Expressive vertical commands and choices.
//!
//! Google M3 Menus Specs and Guidelines define the two color mappings and
//! continuous scrolling layout. Geometry follows AndroidX SegmentedMenuTokens
//! (268d841a45644cadf438fc335c793869728449ec).

use surface::{
    Align, Color, ComputedDom, Corners, Insets, Length, MicroDom, Node, Rect, Role, Style,
    TextAlignment,
};
use surface_app::{
    CursorStyle, DisplayContrast, EditKey, FocusNavigation, Roving, SystemColorPair,
    SystemContrastColors, View,
};

use super::{
    bind_command_item, content_id, icon_view, menu_trigger, CommandMenuItem,
    CommandMenuMeasurement, CommandMenuOptions, MenuPopupMotion,
};
use crate::{
    menu_layout::{place_menu, place_submenu, MenuLayout, MenuPlacement, MIN_ITEM_HEIGHT},
    shape::{self, LayoutDirection},
    typography, Elevation, Theme, VectorIcon,
};

const GROUP_GAP: f32 = 2.;
const GROUP_BLOCK_INSET: f32 = 2.;
const GROUP_INLINE_INSET: f32 = 4.;
const GROUP_DIVIDER: f32 = 1.;
const FACE_HEIGHT: f32 = 44.;
const FACE_PADDING: f32 = 8.;
const FACE_INLINE_INSET: f32 = 12.;
const SLOT_GAP: f32 = 12.;
const ICON_SIZE: f32 = 20.;
const HEADER_MIN: f32 = 28.;
const THUMB_WIDTH: f32 = 4.;
const THUMB_EDGE: f32 = 2.;
const THUMB_VERTICAL: f32 = 4.;
const THUMB_MIN: f32 = 16.;

/// The two Material 3 Expressive vertical menu color mappings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VerticalMenuPalette {
    #[default]
    Standard,
    Vibrant,
}

/// Colors for an Expressive choice menu.
#[derive(Clone, Copy, Debug, Default)]
pub struct VerticalChoiceMenuAppearance {
    pub palette: VerticalMenuPalette,
    /// The host pair for enabled checked rows, when it supplies one.
    pub selected_item: Option<SystemColorPair>,
}

/// One optional named heading and its ordered commands.
pub struct VerticalCommandMenuGroup<'a, M> {
    pub id: &'a str,
    pub label: Option<&'a str>,
    pub items: Vec<CommandMenuItem<'a, M>>,
}

/// The choice state of one vertical menu group, supplied by the caller.
#[derive(Clone, Copy, Debug, Default)]
pub enum VerticalMenuSelection<'a> {
    #[default]
    Commands,
    /// At most one checked item. Pressing it again sends no change.
    Single { selected_id: Option<&'a str> },
    /// Independent choices. The menu stays open while the caller keeps it open.
    Multiple { checked_ids: &'a [&'a str] },
}

/// A named group of commands or checkable items. Each item's message is
/// delivered to the caller, which owns its values and any decision to close.
pub struct VerticalChoiceMenuGroup<'a, M> {
    pub id: &'a str,
    pub label: &'a str,
    pub mode: VerticalMenuSelection<'a>,
    pub items: Vec<CommandMenuItem<'a, M>>,
}

/// The boundary between consecutive groups in a detailed menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VerticalMenuGroupBoundary {
    /// Separate groups with a 2 dp gap when space permits.
    #[default]
    Gap,
    /// Use a passive semantic separator on a continuous surface.
    Divider,
}

/// Appearance and group boundaries for a detailed menu.
#[derive(Clone, Copy, Debug, Default)]
pub struct VerticalDetailMenuAppearance {
    pub choice: VerticalChoiceMenuAppearance,
    pub contrast: DisplayContrast,
    pub boundary: VerticalMenuGroupBoundary,
}

/// A command or choice with passive supporting text.
pub struct VerticalMenuDetailItem<'a, M> {
    pub item: CommandMenuItem<'a, M>,
    pub description: Option<&'a str>,
    pub trailing: Option<VerticalMenuTrailing<'a>>,
}

/// Passive content beside the label. It never adds a second action.
#[derive(Clone, Copy, Debug)]
pub enum VerticalMenuTrailing<'a> {
    Label(&'a str),
    Badge {
        accessible_name: &'a str,
        label: Option<&'a str>,
    },
}

/// An optionally named group of detailed commands or caller-owned choices.
pub struct VerticalMenuDetailGroup<'a, M> {
    pub id: &'a str,
    pub label: Option<&'a str>,
    pub mode: VerticalMenuSelection<'a>,
    pub items: Vec<VerticalMenuDetailItem<'a, M>>,
}

impl<'a, M> From<CommandMenuItem<'a, M>> for VerticalMenuDetailItem<'a, M> {
    fn from(item: CommandMenuItem<'a, M>) -> Self {
        Self {
            item,
            description: None,
            trailing: None,
        }
    }
}

/// A first-level child menu attached to a command row with the same ID.
pub struct VerticalMenuSubmenu<'a, M> {
    pub id: &'a str,
    pub panel_id: &'a str,
    pub label: &'a str,
    pub preferred_width: f32,
    pub groups: Vec<VerticalMenuDetailGroup<'a, M>>,
    pub measurement: &'a CommandMenuMeasurement,
    /// Optional retained paint for this child. Advance it with this row's open state.
    pub motion: Option<&'a MenuPopupMotion>,
    pub on_open: M,
    pub on_close: M,
}

/// Controlled state for a detailed menu with first-level children.
pub struct VerticalMenuSubmenusOptions<'a, M> {
    pub menu: CommandMenuOptions<'a>,
    pub appearance: VerticalDetailMenuAppearance,
    pub active_submenu: Option<&'a str>,
    pub submenus: Vec<VerticalMenuSubmenu<'a, M>>,
    /// Optional retained paint for the parent. Advance it with `menu.open`.
    pub motion: Option<&'a MenuPopupMotion>,
}

enum MenuItem<'a, M> {
    Detail(VerticalMenuDetailItem<'a, M>),
    Rendered { id: &'a str, view: Box<View<M>> },
}
impl<'a, M> From<VerticalMenuDetailItem<'a, M>> for MenuItem<'a, M> {
    fn from(item: VerticalMenuDetailItem<'a, M>) -> Self {
        Self::Detail(item)
    }
}
impl<M> MenuItem<'_, M> {
    fn id(&self) -> &str {
        match self {
            Self::Detail(detail) => detail.item.id,
            Self::Rendered { id, .. } => id,
        }
    }
}

struct MenuGroup<'a, M> {
    id: &'a str,
    label: Option<&'a str>,
    mode: VerticalMenuSelection<'a>,
    items: Vec<MenuItem<'a, M>>,
}

#[derive(Clone, Copy)]
enum RowMode {
    Command,
    Submenu(bool),
    Radio(bool),
    Checkbox(bool),
}

impl VerticalMenuSelection<'_> {
    fn row(self, id: &str) -> RowMode {
        match self {
            Self::Commands => RowMode::Command,
            Self::Single { selected_id } => RowMode::Radio(selected_id == Some(id)),
            Self::Multiple { checked_ids } => RowMode::Checkbox(checked_ids.contains(&id)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct VerticalMenuGeometry {
    width: f32,
    intrinsic_height: f32,
    offset_y: f32,
    groups: usize,
}

impl VerticalMenuGeometry {
    pub(super) fn measure(menu_id: &str, dom: &MicroDom, layout: &ComputedDom) -> Option<Self> {
        let viewport = layout
            .nodes
            .get(dom.by_id(&viewport_id(menu_id))?.index())?
            .bounds;
        let content = dom.by_id(&content_id(menu_id))?;
        let bounds = layout.nodes.get(content.index())?.bounds;
        let mut groups: usize = 0;
        let mut divider_height = 0.;
        for group in dom.children(content) {
            groups += 1;
            divider_height += dom
                .children(group)
                .filter(|&id| dom.get(id).is_ok_and(|node| node.role() == Role::Separator))
                .map(|id| layout.nodes[id.index()].bounds.height)
                .sum::<f32>();
        }
        let gaps = dom.get(content).ok()?.style().gap * groups.saturating_sub(1) as f32;
        let result = Self {
            width: viewport.width,
            intrinsic_height: bounds.height - gaps - divider_height,
            offset_y: (viewport.y - bounds.y).max(0.),
            groups,
        };
        (result.width.is_finite()
            && result.width > 0.
            && result.intrinsic_height.is_finite()
            && result.intrinsic_height > 0.
            && result.offset_y.is_finite())
        .then_some(result)
    }
}

#[derive(Clone, Copy)]
struct MenuColors {
    surface: Color,
    label: Color,
    icon: Color,
    active_icon: Option<Color>,
    layer: Color,
    thumb: Color,
    selected: (Color, Color),
    disabled_selected: Option<(Color, Color)>,
    forced: Option<SystemContrastColors>,
}

#[derive(Clone, Copy)]
struct MenuPresentation {
    colors: MenuColors,
    detail: bool,
    boundary: VerticalMenuGroupBoundary,
}

#[derive(Clone, Copy)]
struct VerticalPlacement {
    menu: MenuLayout,
    separated: bool,
    thumb: Option<Rect>,
}

impl Theme {
    /// Build one anchored Expressive vertical menu from one to three
    /// nonempty groups. Each group and command must have a distinct stable ID.
    /// A nonempty group label names the group and paints a passive heading.
    ///
    /// Use the same measurement and caller-owned open/dismiss flow as
    /// [Self::command_menu]. If measured contents need to scroll, the groups
    /// share a continuous surface and a passive thumb follows the viewport.
    pub fn vertical_command_menu<'a, M: 'a>(
        &self,
        options: CommandMenuOptions<'_>,
        palette: VerticalMenuPalette,
        trigger: View<M>,
        groups: impl IntoIterator<Item = VerticalCommandMenuGroup<'a, M>>,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        self.vertical_menu(
            options,
            MenuPresentation {
                colors: self.vertical_menu_colors(palette),
                detail: false,
                boundary: VerticalMenuGroupBoundary::Gap,
            },
            trigger,
            groups.into_iter().map(|group| MenuGroup {
                id: group.id,
                label: group.label,
                mode: VerticalMenuSelection::Commands,
                items: group
                    .items
                    .into_iter()
                    .map(|item| MenuItem::Detail(item.into()))
                    .collect(),
            }),
            on_dismiss,
            measurement,
        )
    }

    /// Build an anchored Expressive menu from up to three nonempty groups.
    /// Give each checkable group a nonblank localized label. Use distinct
    /// stable IDs for groups and items.
    ///
    /// Unchecked single choices and enabled multiple choices send the item's
    /// message through the normal menu action. Pressing the checked single
    /// choice sends no message. The caller supplies the committed values and
    /// decides whether an accepted action closes the menu.
    ///
    /// Checkable rows reserve a logical leading slot. A check replaces any
    /// leading icon while the item is selected.
    pub fn vertical_choice_menu<'a, M: 'a>(
        &self,
        options: CommandMenuOptions<'_>,
        palette: VerticalMenuPalette,
        trigger: View<M>,
        groups: impl IntoIterator<Item = VerticalChoiceMenuGroup<'a, M>>,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        self.vertical_choice_menu_with_appearance(
            options,
            VerticalChoiceMenuAppearance {
                palette,
                selected_item: None,
            },
            trigger,
            groups,
            on_dismiss,
            measurement,
        )
    }

    /// Build an Expressive choice menu with a host selection color pair.
    /// The pair colors the face and content of enabled checked rows.
    /// The palette supplies the group, command, focus, and disabled colors.
    pub fn vertical_choice_menu_with_appearance<'a, M: 'a>(
        &self,
        options: CommandMenuOptions<'_>,
        appearance: VerticalChoiceMenuAppearance,
        trigger: View<M>,
        groups: impl IntoIterator<Item = VerticalChoiceMenuGroup<'a, M>>,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        let mut colors = self.vertical_menu_colors(appearance.palette);
        if let Some(pair) = appearance.selected_item {
            colors.selected = (pair.background, pair.foreground);
        }
        self.vertical_menu(
            options,
            MenuPresentation {
                colors,
                detail: false,
                boundary: VerticalMenuGroupBoundary::Gap,
            },
            trigger,
            groups.into_iter().map(|group| MenuGroup {
                id: group.id,
                label: Some(group.label),
                mode: group.mode,
                items: group
                    .items
                    .into_iter()
                    .map(|item| MenuItem::Detail(item.into()))
                    .collect(),
            }),
            on_dismiss,
            measurement,
        )
    }

    /// Build a vertical menu with supporting text and passive trailing content.
    /// The caller owns choice state and decides when actions close the menu.
    /// The caller also supplies a trigger styled for the same display contrast.
    /// Forced colors use the Button pair for enabled rows, Canvas for disabled
    /// rows, and the selected-item pair, or Highlight when it is unavailable. The focus
    /// outline is separate from selection paint.
    pub fn vertical_detail_menu<'a, M: 'a>(
        &self,
        options: CommandMenuOptions<'_>,
        appearance: VerticalDetailMenuAppearance,
        trigger: View<M>,
        groups: impl IntoIterator<Item = VerticalMenuDetailGroup<'a, M>>,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        let colors = self.vertical_detail_colors(appearance);
        self.vertical_menu(
            options,
            MenuPresentation {
                colors,
                detail: true,
                boundary: appearance.boundary,
            },
            trigger,
            groups.into_iter().map(|group| MenuGroup {
                id: group.id,
                label: group.label,
                mode: group.mode,
                items: group.items.into_iter().map(Into::into).collect(),
            }),
            on_dismiss,
            measurement,
        )
    }

    /// Build an Expressive menu with one controlled child menu at a time.
    /// Measure each child with its panel ID and the matching parent row ID.
    pub fn vertical_detail_menu_with_submenus<'a, M: Clone + 'static>(
        &self,
        options: VerticalMenuSubmenusOptions<'a, M>,
        trigger: View<M>,
        groups: impl IntoIterator<Item = VerticalMenuDetailGroup<'a, M>>,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        let VerticalMenuSubmenusOptions {
            menu,
            appearance,
            active_submenu,
            mut submenus,
            motion,
        } = options;
        let trigger = menu_trigger(trigger);
        let scope = super::command_menu_scope(menu.id);
        let mounted = motion.map_or(menu.open, |track| track.should_mount(menu.open));
        let Some(anchor) = measurement.anchor().filter(|_| mounted) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let groups: Vec<_> = groups
            .into_iter()
            .filter(|g| !g.items.is_empty())
            .take(4)
            .collect();
        if !(1..=3).contains(&groups.len()) {
            return scope.children([trigger.menu_expanded(false)]);
        }
        let colors = self.vertical_detail_colors(appearance);
        let minimum = detail_minimum(&groups);
        let Some(parent_placement) = placement(
            |height| place_menu(anchor, (menu.preferred_width, height), menu.direction),
            menu.direction,
            minimum,
            groups.len(),
            measurement.vertical,
            appearance.boundary == VerticalMenuGroupBoundary::Gap,
        ) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let first = groups[0].items[0].item.id.to_owned();
        let mut child_panel = None;
        let mut escape = None;
        let mut rendered_groups = Vec::new();
        for group in groups {
            let count = group.items.len();
            let mut items = Vec::new();
            for (position, mut detail) in group.items.into_iter().enumerate() {
                let id = detail.item.id;
                let Some(index) = submenus.iter().position(|sub| {
                    sub.id == id && matches!(group.mode, VerticalMenuSelection::Commands)
                }) else {
                    items.push(MenuItem::Detail(detail));
                    continue;
                };
                let submenu = submenus.remove(index);
                let valid_groups: Vec<_> = submenu
                    .groups
                    .into_iter()
                    .filter(|g| !g.items.is_empty())
                    .take(4)
                    .collect();
                let target = valid_groups
                    .first()
                    .and_then(|g| g.items.first())
                    .map(|item| item.item.id);
                let child_placement = submenu.measurement.anchor().and_then(|anchor| {
                    if !(1..=3).contains(&valid_groups.len()) {
                        return None;
                    }
                    placement(
                        |height| {
                            place_submenu(anchor, (submenu.preferred_width, height), menu.direction)
                                .map(|bounds| MenuLayout {
                                    bounds,
                                    placement: MenuPlacement::Trailing,
                                })
                        },
                        menu.direction,
                        detail_minimum(&valid_groups),
                        valid_groups.len(),
                        submenu.measurement.vertical,
                        appearance.boundary == VerticalMenuGroupBoundary::Gap,
                    )
                    .map(|layout| (anchor, layout))
                });
                let available = target
                    .zip(child_placement)
                    .filter(|_| !detail.item.disabled);
                let open = menu.open
                    && active_submenu == Some(id)
                    && available.is_some()
                    && child_panel.is_none();
                let departing = (!menu.open || active_submenu.is_none())
                    && child_panel.is_none()
                    && submenu
                        .motion
                        .is_some_and(|track| track.should_mount(false));
                detail.item.disabled |= available.is_none();
                detail.item.on_press = submenu.on_open.clone();
                let mut row = self.vertical_menu_item(
                    detail,
                    RowMode::Submenu(open),
                    position,
                    count,
                    menu.direction,
                    colors,
                );
                if let Some((target, (child_anchor, child_placement))) = available {
                    let bounds = child_placement.menu.bounds;
                    let (open_key, close_key) = match menu.direction {
                        LayoutDirection::LeftToRight => (EditKey::Right, EditKey::Left),
                        LayoutDirection::RightToLeft => (EditKey::Left, EditKey::Right),
                    };
                    let focus_target = target.to_owned();
                    let message = submenu.on_open.clone();
                    row = row
                        .on_press_then_focus(submenu.on_open, focus_target.clone())
                        .accessible_activation()
                        .suppress_repeated_activation()
                        .cursor(CursorStyle::Pointer)
                        .on_focus_navigation(move |key| {
                            (key == open_key).then(|| FocusNavigation {
                                target: focus_target.clone(),
                                message: message.clone(),
                            })
                        });
                    if open || departing {
                        let child_options = CommandMenuOptions {
                            id: submenu.panel_id,
                            label: submenu.label,
                            trigger_id: id,
                            open: true,
                            direction: menu.direction,
                            preferred_width: submenu.preferred_width,
                            restore_focus_to: None,
                        };
                        let mut child_groups = Vec::new();
                        for child_group in valid_groups {
                            let count = child_group.items.len();
                            let mut child_items = Vec::new();
                            for (position, detail) in child_group.items.into_iter().enumerate() {
                                let child_id = detail.item.id;
                                let mode = child_group.mode.row(child_id);
                                let close = submenu.on_close.clone();
                                let return_to = id.to_owned();
                                let view = self
                                    .vertical_menu_item(
                                        detail,
                                        mode,
                                        position,
                                        count,
                                        menu.direction,
                                        colors,
                                    )
                                    .on_focus_navigation(move |key| {
                                        (key == close_key).then(|| FocusNavigation {
                                            target: return_to.clone(),
                                            message: close.clone(),
                                        })
                                    });
                                child_items.push(MenuItem::Rendered {
                                    id: child_id,
                                    view: Box::new(view),
                                });
                            }
                            child_groups.push(MenuGroup {
                                id: child_group.id,
                                label: child_group.label,
                                mode: child_group.mode,
                                items: child_items,
                            });
                        }
                        let panel = self
                            .vertical_menu_panel(
                                &child_options,
                                child_placement,
                                child_groups,
                                colors,
                                appearance.boundary,
                            )
                            .restore_focus_in_subtree_on_removal(id);
                        let panel = if let Some(track) = submenu.motion {
                            panel.paint_subtree_transform(track.painter(
                                bounds,
                                child_anchor.trigger,
                                child_anchor.viewport,
                            ))
                        } else {
                            panel
                        };
                        child_panel = Some(if open {
                            panel
                        } else {
                            let fallback = if menu.open {
                                id
                            } else {
                                menu.restore_focus_to.unwrap_or(menu.trigger_id)
                            };
                            panel
                                .retiring_modal_overlay()
                                .without_interaction(Some(fallback))
                        });
                        if open {
                            escape = Some(submenu.on_close);
                        }
                    }
                }
                items.push(MenuItem::Rendered {
                    id,
                    view: Box::new(row),
                });
            }
            rendered_groups.push(MenuGroup {
                id: group.id,
                label: group.label,
                mode: group.mode,
                items,
            });
        }
        let panel = self.vertical_menu_panel(
            &menu,
            parent_placement,
            rendered_groups,
            colors,
            appearance.boundary,
        );
        let panel = if let Some(track) = motion {
            panel.paint_subtree_transform(track.painter(
                parent_placement.menu.bounds,
                anchor.trigger,
                anchor.viewport,
            ))
        } else {
            panel
        };
        let panel = if menu.open {
            panel
        } else {
            panel
                .retiring_modal_overlay()
                .without_interaction(Some(menu.restore_focus_to.unwrap_or(menu.trigger_id)))
        };
        let scope = scope.children(
            std::iter::once(trigger.menu_expanded(menu.open))
                .chain(std::iter::once(panel))
                .chain(child_panel),
        );
        if !menu.open {
            return scope;
        }
        let scope = scope
            .modal_overlay_descendants(on_dismiss)
            .modal_initial_focus(first)
            .modal_focus_fallback(menu.restore_focus_to.unwrap_or(menu.trigger_id))
            .dismiss_modal_on_tab();
        if let Some(close) = escape {
            scope.modal_escape_with(close)
        } else {
            scope
        }
    }

    fn vertical_menu<'a, M: 'a>(
        &self,
        options: CommandMenuOptions<'_>,
        presentation: MenuPresentation,
        trigger: View<M>,
        groups: impl IntoIterator<Item = MenuGroup<'a, M>>,
        on_dismiss: M,
        measurement: &CommandMenuMeasurement,
    ) -> View<M> {
        let MenuPresentation {
            colors,
            detail: allow_unnamed_choices,
            boundary,
        } = presentation;
        let trigger = menu_trigger(trigger);
        let scope = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-scope", options.id))
                .styled(Style::column()),
        );
        let Some(anchor) = measurement.anchor.filter(|_| options.open) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let groups: Vec<_> = groups
            .into_iter()
            .filter(|group| !group.items.is_empty())
            .take(4)
            .collect();
        if !(1..=3).contains(&groups.len())
            || (!allow_unnamed_choices
                && groups.iter().any(|group| {
                    !matches!(group.mode, VerticalMenuSelection::Commands)
                        && group_label(group.label).is_none()
                }))
        {
            return scope.children([trigger.menu_expanded(false)]);
        }
        let minimum = groups
            .iter()
            .map(|group| {
                2. * GROUP_BLOCK_INSET
                    + group.items.len() as f32 * MIN_ITEM_HEIGHT
                    + group_label(group.label).map_or(0., |_| HEADER_MIN)
            })
            .sum::<f32>();
        let Some(placement) = placement(
            |height| place_menu(anchor, (options.preferred_width, height), options.direction),
            options.direction,
            minimum,
            groups.len(),
            measurement.vertical,
            boundary == VerticalMenuGroupBoundary::Gap,
        ) else {
            return scope.children([trigger.menu_expanded(false)]);
        };
        let first = groups[0].items[0].id().to_owned();
        let panel = self.vertical_menu_panel(&options, placement, groups, colors, boundary);
        scope
            .children([trigger.menu_expanded(true), panel])
            .modal_overlay_descendants(on_dismiss)
            .modal_initial_focus(first)
            .modal_focus_fallback(options.restore_focus_to.unwrap_or(options.trigger_id))
            .dismiss_modal_on_tab()
    }

    fn vertical_detail_colors(&self, appearance: VerticalDetailMenuAppearance) -> MenuColors {
        if let DisplayContrast::Forced(system) = appearance.contrast {
            let selected = system.selected_item.unwrap_or(system.highlight);
            return MenuColors {
                surface: system.canvas.background,
                label: system.button.foreground,
                icon: system.button.foreground,
                active_icon: None,
                layer: system.button.foreground,
                thumb: system.canvas.foreground,
                selected: (selected.background, selected.foreground),
                disabled_selected: None,
                forced: Some(system),
            };
        }
        let mut colors = self.vertical_menu_colors(appearance.choice.palette);
        if let Some(pair) = appearance.choice.selected_item {
            colors.selected = (pair.background, pair.foreground);
        }
        colors
    }

    fn vertical_menu_colors(&self, palette: VerticalMenuPalette) -> MenuColors {
        match palette {
            VerticalMenuPalette::Standard => MenuColors {
                surface: self.colors.surface_container_low,
                label: self.colors.on_surface,
                icon: self.colors.on_surface_variant,
                active_icon: None,
                layer: self.colors.on_surface,
                thumb: self.colors.outline,
                selected: (
                    self.colors.tertiary_container,
                    self.colors.on_tertiary_container,
                ),
                forced: None,
                disabled_selected: Some((
                    disabled_color(self.colors.tertiary_container),
                    disabled_color(self.colors.on_tertiary_container),
                )),
            },
            VerticalMenuPalette::Vibrant => MenuColors {
                surface: self.colors.tertiary_container,
                label: self.colors.on_tertiary_container,
                icon: self.colors.on_tertiary_container,
                active_icon: Some(self.colors.tertiary),
                layer: self.colors.on_tertiary_container,
                thumb: self.colors.on_tertiary_container,
                selected: (self.colors.tertiary, self.colors.on_tertiary),
                // The Vibrant tokens give disabled ink opacity but no
                // distinct disabled selected surface or ink role.
                disabled_selected: None,
                forced: None,
            },
        }
    }

    fn vertical_menu_panel<M>(
        &self,
        options: &CommandMenuOptions<'_>,
        placement: VerticalPlacement,
        groups: Vec<MenuGroup<'_, M>>,
        colors: MenuColors,
        boundary: VerticalMenuGroupBoundary,
    ) -> View<M> {
        let count = groups.len();
        let gap = if placement.separated { GROUP_GAP } else { 0. };
        let content = View::new(
            Node::new(Role::Group, "")
                .id(content_id(options.id))
                .styled(Style::column().width(Length::Percent(1.)).gap(gap)),
        )
        .children(groups.into_iter().enumerate().map(|(index, group)| {
            self.vertical_menu_group(
                group,
                (index, count),
                placement.separated,
                options.direction,
                colors,
                boundary,
            )
        }));
        let scroller = View::new(
            Node::new(Role::Group, "")
                .id(viewport_id(options.id))
                .styled(
                    Style::column()
                        .height(Length::Px(0.))
                        .grow(1.)
                        .clip(!placement.separated),
                ),
        )
        .children([content])
        .vertical_touch_scroll()
        .accessibility_scroll_pages()
        .observe_scroll_geometry();
        let bounds = placement.menu.bounds;
        let mut style = Style::column()
            .width(Length::Px(bounds.width))
            .height(Length::Px(bounds.height))
            .fixed(Insets {
                left: Length::Px(bounds.x),
                top: Length::Px(bounds.y),
                ..Insets::default()
            });
        if !placement.separated {
            style = style.background(colors.surface).corners(shape::LARGE);
            if let Some(system) = colors.forced {
                style = style.border(2., system.canvas.foreground);
            }
        }
        let mut panel = Node::new(Role::Menu, options.label)
            .id(options.id)
            .styled(style);
        if !placement.separated {
            panel = panel
                .box_shadows(self.elevation(Elevation::Level2))
                .inactive_menu_corners(shape::SMALL);
        }
        let thumb = placement.thumb.map(|rect| {
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("{}-scroll-thumb", options.id))
                    .styled(
                        Style::column()
                            .width(Length::Px(rect.width))
                            .height(Length::Px(rect.height))
                            .absolute(Insets {
                                left: Length::Px(rect.x),
                                top: Length::Px(rect.y),
                                ..Insets::default()
                            })
                            .background(colors.thumb)
                            .corners(shape::FULL),
                    ),
            )
            .without_interaction(None)
        });
        View::new(panel)
            .children(std::iter::once(scroller).chain(thumb))
            .roving(Roving::vertical(false))
            .menu_keyboard_navigation()
    }

    fn vertical_menu_group<M>(
        &self,
        group: MenuGroup<'_, M>,
        position: (usize, usize),
        separated: bool,
        direction: LayoutDirection,
        colors: MenuColors,
        boundary: VerticalMenuGroupBoundary,
    ) -> View<M> {
        let (index, count) = position;
        let label = group_label(group.label);
        let mut style = Style::column().padding(GROUP_BLOCK_INSET);
        if separated {
            style = style
                .background(colors.surface)
                .corners(position_corners(index, count, 16., 8.));
            if let Some(system) = colors.forced {
                style = style.border(2., system.canvas.foreground);
            }
        }
        let mut owner = Node::new(Role::Group, label.unwrap_or_default())
            .id(group.id)
            .styled(style);
        if separated {
            owner = owner.box_shadows(self.elevation(Elevation::Level2));
        }
        let heading = label.map(|label| {
            View::new(
                Node::new(Role::Text, "")
                    .id(format!("{}-header", group.id))
                    .text(label)
                    .text_alignment(text_alignment(direction))
                    .styled(
                        Style::column()
                            .padding(GROUP_INLINE_INSET)
                            .with_text_style(typography::BODY_MEDIUM)
                            .foreground(
                                colors
                                    .forced
                                    .map_or(colors.icon, |system| system.canvas.foreground),
                            ),
                    ),
            )
            .without_interaction(None)
        });
        let length = group.items.len();
        let mode = group.mode;
        let divider = (index > 0 && !separated).then(|| {
            let ink = colors.forced.map_or(self.colors.outline_variant, |system| {
                system.canvas.foreground
            });
            let node = Node::new(Role::Separator, "").styled(
                Style::column()
                    .height(Length::Px(GROUP_DIVIDER))
                    .background(ink),
            );
            let node = if boundary == VerticalMenuGroupBoundary::Divider {
                node.id(format!("{}-separator", group.id))
            } else {
                node
            };
            View::new(node)
        });
        let items = group
            .items
            .into_iter()
            .enumerate()
            .map(|(position, item)| match item {
                MenuItem::Detail(item) => {
                    let row = mode.row(item.item.id);
                    self.vertical_menu_item(item, row, position, length, direction, colors)
                }
                MenuItem::Rendered { view, .. } => *view,
            });
        let content = View::new(
            Node::new(Role::Group, "").styled(Style::column().width(Length::Px(0.)).grow(1.)),
        )
        .children(heading.into_iter().chain(items));
        let inline_inset =
            || {
                View::new(Node::new(Role::Group, "").styled(
                    Style::column().width(Length::Px(GROUP_INLINE_INSET - GROUP_BLOCK_INSET)),
                ))
                .without_interaction(None)
            };
        let row = View::new(Node::new(Role::Group, "").styled(Style::row())).children([
            inline_inset(),
            content,
            inline_inset(),
        ]);
        View::new(owner).children(divider.into_iter().chain([row]))
    }

    fn vertical_menu_item<M>(
        &self,
        detail: VerticalMenuDetailItem<'_, M>,
        mode: RowMode,
        position: usize,
        count: usize,
        direction: LayoutDirection,
        colors: MenuColors,
    ) -> View<M> {
        let VerticalMenuDetailItem {
            item,
            description,
            trailing: detail_trailing,
        } = detail;
        let checkable = matches!(mode, RowMode::Radio(_) | RowMode::Checkbox(_));
        let checked = matches!(mode, RowMode::Radio(true) | RowMode::Checkbox(true));
        let active = matches!(mode, RowMode::Submenu(true));
        let active_icon_ink = colors.active_icon.filter(|_| !checked && !item.disabled);
        let corners = if checked {
            shape::MEDIUM
        } else if count == 1 {
            shape::EXTRA_SMALL
        } else {
            position_corners(position, count, 12., 4.)
        };
        let selected_colors = if checked && !item.disabled {
            Some(colors.selected)
        } else if checked {
            colors.disabled_selected
        } else {
            None
        };
        let (label_ink, icon_ink) = if let Some((_, ink)) = selected_colors {
            (ink, ink)
        } else if item.disabled {
            let ink = colors
                .forced
                .and_then(|system| system.disabled_text)
                .unwrap_or_else(|| {
                    disabled_color(
                        colors
                            .forced
                            .map_or(colors.label, |system| system.canvas.foreground),
                    )
                });
            (ink, ink)
        } else {
            (colors.label, colors.icon)
        };
        let text = View::new(
            Node::new(Role::Text, "")
                .id(format!("{}-label", item.id))
                .text(item.label)
                .text_alignment(text_alignment(direction))
                .shrink_to_fit_width()
                .styled(
                    Style::column()
                        .grow(1.)
                        .with_text_style(typography::LABEL_LARGE)
                        .foreground(label_ink),
                ),
        )
        .without_interaction(None);
        let leading_id = || format!("{}-leading", item.id);
        let leading = if checkable {
            Some(choice_leading(
                leading_id(),
                item.leading_icon,
                checked,
                icon_ink,
                active_icon_ink,
            ))
        } else {
            item.leading_icon
                .map(|icon| icon_view(leading_id(), &icon, icon_ink, ICON_SIZE, active_icon_ink))
        };
        let trailing = if matches!(mode, RowMode::Submenu(_)) {
            Some(super::submenu::chevron(
                item.id,
                direction,
                icon_ink,
                active_icon_ink,
            ))
        } else {
            item.trailing_icon.map(|icon| {
                icon_view(
                    format!("{}-trailing", item.id),
                    &icon,
                    icon_ink,
                    ICON_SIZE,
                    active_icon_ink,
                )
            })
        };
        let mut row = Node::new(Role::Group, "").styled(
            Style::row()
                .width(Length::Px(0.))
                .grow(1.)
                .gap(SLOT_GAP)
                .align(Align::Center),
        );
        if direction == LayoutDirection::RightToLeft {
            row = row.reverse_row();
        }
        let has_description = description.is_some();
        let has_details = has_description || detail_trailing.is_some();
        let description = description.map(|description| {
            View::new(
                Node::new(Role::Text, "")
                    .id(format!("{}-description", item.id))
                    .text(description)
                    .text_alignment(text_alignment(direction))
                    .shrink_to_fit_width()
                    .styled(
                        Style::column()
                            .with_text_style(typography::BODY_SMALL)
                            .foreground(icon_ink),
                    ),
            )
        });
        let text = if let Some(description) = description {
            View::new(
                Node::new(Role::Group, "").styled(Style::column().width(Length::Px(0.)).grow(1.)),
            )
            .children([text, description])
        } else {
            text
        };
        let detail_trailing = detail_trailing.map(|content| match content {
            VerticalMenuTrailing::Label(label) => View::new(
                Node::new(Role::Text, "")
                    .id(format!("{}-trailing-label", item.id))
                    .text(label)
                    .text_alignment(text_alignment(direction))
                    .styled(
                        Style::column()
                            .with_text_style(typography::LABEL_LARGE)
                            .foreground(icon_ink),
                    ),
            ),
            VerticalMenuTrailing::Badge {
                accessible_name,
                label,
            } => {
                let id = format!("{}-trailing-badge", item.id);
                if let Some(system) = colors.forced {
                    // Badge paints its own surface and text. Keep them as a
                    // matched system pair, including when its row is disabled.
                    let has_badge_label = label
                        .and_then(|label| label.lines().next())
                        .is_some_and(|label| !label.trim().is_empty());
                    let canvas = if item.disabled && has_badge_label {
                        (icon_ink, system.canvas.background)
                    } else if item.disabled {
                        (system.canvas.background, icon_ink)
                    } else {
                        (system.canvas.background, system.canvas.foreground)
                    };
                    Theme::from_forced_colors(
                        canvas,
                        (system.button.background, system.button.foreground),
                        self.is_dark,
                    )
                    .badge(&id, accessible_name, label)
                } else {
                    self.badge(&id, accessible_name, label)
                }
            }
        });
        let interior = View::new(row).children(
            leading
                .into_iter()
                .chain([text])
                .chain(detail_trailing)
                .chain(trailing),
        );
        let mut face = Style::row()
            .align(Align::Center)
            .padding(FACE_PADDING)
            .corners(corners)
            .state_layer(colors.layer);
        face.min_height = FACE_HEIGHT;
        // Keep the 12 dp inline spacing independent of the vertical padding.
        let side = || {
            View::new(
                Node::new(Role::Group, "")
                    .styled(Style::row().width(Length::Px(FACE_INLINE_INSET - FACE_PADDING))),
            )
        };
        if let Some((surface, ink)) = selected_colors {
            face = face.background(surface).state_layer(ink);
        } else if let Some(system) = colors.forced {
            if item.disabled {
                face = face.background(system.canvas.background);
            } else {
                face = face
                    .background(system.button.background)
                    .state_layer(system.button.foreground);
            }
        }
        if active && !item.disabled {
            let (backing, tint) = colors
                .forced
                .map_or((colors.surface, colors.layer), |system| {
                    (system.button.background, system.button.foreground)
                });
            face = face.background(crate::tokens::blend(backing, tint, 0.08));
        }
        let face = Node::new(Role::Group, "")
            .id(format!("{}-face", item.id))
            .disabled(item.disabled)
            .state_layer_alphas(20, 26, 26)
            .keyboard_focus_only()
            .mouse_hover_only()
            .styled(face);
        let face = View::new(face).children([side(), interior, side()]);
        let face = if has_details {
            face
        } else {
            face.without_interaction(None)
        };
        let mut owner = Style::column().justify(Align::Center).corners(corners);
        owner.min_height = MIN_ITEM_HEIGHT;
        let node = Node::new(Role::MenuItem, item.label)
            .id(item.id)
            .disabled(item.disabled)
            .focus_color(
                colors
                    .forced
                    .map_or(self.colors.secondary, |system| system.canvas.foreground),
            )
            .focus_outline_width(3.)
            .keyboard_focus_only()
            .mouse_hover_only()
            .styled(owner);
        let node = if item.disabled {
            node
        } else {
            node.press_ripple_to_first_child()
                .press_ripple_without_activation()
        };
        let node = if has_description {
            node.described_by_text(format!("{}-description", item.id))
        } else {
            node
        };
        let node = match mode {
            RowMode::Command => node,
            RowMode::Submenu(open) => node.submenu_expanded(open),
            RowMode::Radio(checked) => node.menu_radio_checked(checked),
            RowMode::Checkbox(checked) => node.checked(checked),
        };
        let view = View::new(node)
            .children([face])
            .accessibility_scroll_into_view();
        if !item.disabled && matches!(mode, RowMode::Radio(true)) {
            view
        } else {
            bind_command_item(view, item.disabled, item.on_press)
        }
    }
}

fn detail_minimum<M>(groups: &[VerticalMenuDetailGroup<'_, M>]) -> f32 {
    groups
        .iter()
        .map(|group| {
            2. * GROUP_BLOCK_INSET
                + group.items.len() as f32 * MIN_ITEM_HEIGHT
                + group_label(group.label).map_or(0., |_| HEADER_MIN)
        })
        .sum::<f32>()
}

fn disabled_color(Color(r, g, b, _): Color) -> Color {
    Color(r, g, b, 97)
}

fn choice_leading<M>(
    id: String,
    icon: Option<VectorIcon>,
    checked: bool,
    ink: Color,
    active_ink: Option<Color>,
) -> View<M> {
    let artwork = if checked {
        VectorIcon::new([
            [9., 16.2],
            [4.8, 12.],
            [3.4, 13.4],
            [9., 19.],
            [21., 7.],
            [19.6, 5.6],
        ])
    } else {
        icon
    };
    if let Some(artwork) = artwork {
        return icon_view(id, &artwork, ink, ICON_SIZE, active_ink);
    }
    let edge = Length::Px(ICON_SIZE);
    View::new(
        Node::new(Role::Group, "")
            .id(id)
            .styled(Style::column().width(edge).height(edge)),
    )
    .without_interaction(None)
}

fn position_corners(index: usize, count: usize, outer: f32, inner: f32) -> Corners {
    let top = if index == 0 { outer } else { inner };
    let bottom = if index + 1 == count { outer } else { inner };
    Corners::new(top, top, bottom, bottom)
}

fn group_label(label: Option<&str>) -> Option<&str> {
    label.filter(|label| !label.trim().is_empty())
}

fn text_alignment(direction: LayoutDirection) -> TextAlignment {
    match direction {
        LayoutDirection::LeftToRight => TextAlignment::Left,
        LayoutDirection::RightToLeft => TextAlignment::Right,
    }
}

fn viewport_id(menu_id: &str) -> String {
    format!("{menu_id}-viewport")
}

fn placement(
    plan: impl Fn(f32) -> Option<MenuLayout>,
    direction: LayoutDirection,
    minimum: f32,
    count: usize,
    geometry: Option<VerticalMenuGeometry>,
    separate_groups: bool,
) -> Option<VerticalPlacement> {
    let minimum_layout = plan(minimum)?;
    let geometry = geometry.filter(|geometry| {
        geometry.groups == count && (geometry.width - minimum_layout.bounds.width).abs() <= 0.5
    });
    let intrinsic = geometry.map_or(minimum, |geometry| geometry.intrinsic_height.max(minimum));
    let boundaries = count.saturating_sub(1) as f32;
    // Keep the viewport clipped until Runtime clears an old scroll offset.
    // The separated layout can then let the group shadows escape the viewport.
    if separate_groups && geometry.is_some_and(|geometry| geometry.offset_y == 0.) && count > 1 {
        let gapped = intrinsic + GROUP_GAP * boundaries;
        if let Some(menu) = plan(gapped).filter(|layout| layout.bounds.height >= gapped) {
            return Some(VerticalPlacement {
                menu,
                separated: true,
                thumb: None,
            });
        }
    }
    let continuous = intrinsic + GROUP_DIVIDER * boundaries;
    let menu = plan(continuous)?;
    let thumb = geometry
        .and_then(|geometry| scroll_thumb(menu.bounds, continuous, geometry.offset_y, direction));
    Some(VerticalPlacement {
        menu,
        separated: false,
        thumb,
    })
}

fn scroll_thumb(
    bounds: Rect,
    content_height: f32,
    offset: f32,
    direction: LayoutDirection,
) -> Option<Rect> {
    let track = bounds.height - 2. * THUMB_VERTICAL;
    let overflow = content_height - bounds.height;
    if bounds.width < THUMB_WIDTH + 2. * THUMB_EDGE || track <= THUMB_MIN || overflow <= 0. {
        return None;
    }
    let height = (track * bounds.height / content_height).clamp(THUMB_MIN, track);
    let y = THUMB_VERTICAL + (track - height) * (offset / overflow).clamp(0., 1.);
    let x = match direction {
        LayoutDirection::LeftToRight => bounds.width - THUMB_WIDTH - THUMB_EDGE,
        LayoutDirection::RightToLeft => THUMB_EDGE,
    };
    Some(Rect::new(x, y, THUMB_WIDTH, height))
}
