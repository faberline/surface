//! Material 3 primary and secondary tabs with caller-owned selection.

use std::collections::BTreeSet;

use surface::{
    Align, Color, Corners, Insets, Length, Node, Role, Style, TextAlignment, TextMeasurer,
    TextScaling, TextStyle,
};
use surface_app::{CursorStyle, DisplayContrast, Roving, View};

use crate::{
    badge::badge_headroom_with_minimum, shape::LayoutDirection, typography, BadgeContent,
    BadgedAnchorOptions, Theme, VectorIcon,
};

mod motion;
mod page_swipe;
pub use motion::{TabBarInput, TabBarMotion};
pub use page_swipe::{SwipeableTabPanelOptions, TabPageSwipe, TabPageSwipeInput};

const MIN_TARGET: f32 = 48.;
const SCROLL_CELL_MIN: f32 = 90.;
const SCROLL_EDGE: f32 = 52.;
const ICON_SIZE: f32 = 24.;
const CELL_PADDING: f32 = 8.;
const STACKED_BADGE_PADDING: f32 = 6.;
const INLINE_ICON_GAP: f32 = 8.;
const INLINE_BADGE_GAP: f32 = 4.;
const DIVIDER_HEIGHT: f32 = 1.;
const FOCUS_WIDTH: f32 = 3.;
const FOCUS_RADIUS: f32 = 14.;
const HOVER_ALPHA: u8 = 20;
const INTERACTION_ALPHA: u8 = 26;

/// A Material 3 tab strip's location in the page hierarchy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabBarKind {
    #[default]
    Primary,
    Secondary,
}

impl TabBarKind {
    fn indicator_height(self) -> f32 {
        match self {
            Self::Primary => 3.,
            Self::Secondary => 2.,
        }
    }
}

/// A single row of equal cells or a clipped row of natural-width cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabBarLayout {
    #[default]
    Fixed,
    Scrollable,
}

/// Choose whether keyboard navigation selects the newly focused tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabActivation {
    #[default]
    Manual,
    /// Use when the caller can display the destination immediately.
    Automatic,
}

/// View settings. Pass the same values to the retained motion controller.
#[derive(Clone, Copy, Debug)]
pub struct TabBarOptions<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub kind: TabBarKind,
    pub layout: TabBarLayout,
    pub direction: LayoutDirection,
    pub available_width: f32,
    pub text_scale: f32,
    /// The accepted tab key. `None` leaves all choices unselected.
    pub selected: Option<&'a str>,
    pub activation: TabActivation,
}

/// One labeled tab, its optional icon, and its controlled selection request.
pub struct TabItem<'a, M> {
    pub id: &'a str,
    pub label: &'a str,
    pub name: Option<&'a str>,
    pub icon: Option<VectorIcon>,
    pub disabled: bool,
    pub panel_id: &'a str,
    pub on_select: M,
}

impl<'a, M> TabItem<'a, M> {
    /// Build an icon-only tab with a localized accessible name.
    ///
    /// Use a simple, recognizable icon. The visible label is empty by design;
    /// the name is still announced as the tab's accessible name.
    pub fn icon_only(
        id: &'a str,
        name: &'a str,
        icon: &'a VectorIcon,
        panel_id: &'a str,
        on_select: M,
    ) -> Self {
        Self {
            id,
            label: "",
            name: Some(name),
            icon: Some(icon.clone()),
            disabled: false,
            panel_id,
            on_select,
        }
    }

    fn is_icon_only(&self) -> bool {
        self.label.is_empty() && self.name.is_some() && self.icon.is_some()
    }
}

/// One tab with an optional decorative status badge.
///
/// Put the badge meaning in `item.name` once when it should be announced.
/// The badge itself has no separate accessibility node or action.
pub struct BadgedTabItem<'a, M> {
    pub item: TabItem<'a, M>,
    pub badge: BadgeContent<'a>,
}

/// A tab bar needs valid options and labels that fit its viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabLabelFitError<'a> {
    /// The tab bar options or items would be rejected by the builder.
    InvalidItems,
    /// This tab needs a shorter visible label or a wider viewport.
    LabelNeedsMoreRoom(&'a str),
}

impl<'a> TabBarOptions<'a> {
    /// Fit tab labels into at most two lines with the renderer's text measurer.
    ///
    /// This can change a fixed strip to a scrollable strip. Use the returned
    /// options for both the view and its retained motion. Use `BadgeContent::Hidden`
    /// for tabs without badges. Set `text_scale` to the application's active text
    /// scale so inline badges reserve the same room during paint.
    /// Each item reserves its companion badge ID even when that badge is hidden.
    ///
    /// If even a scrollable cell cannot fit its full label, this reports the
    /// tab ID. The caller can supply a shorter visible label and keep its full
    /// accessible name. This method leaves existing builders unchanged.
    /// See the [Material Tabs guidelines](https://m3.material.io/components/tabs/guidelines).
    pub fn fit_labels<'item, M>(
        mut self,
        items: &[BadgedTabItem<'item, M>],
        fonts: &mut dyn TextMeasurer,
    ) -> Result<Self, TabLabelFitError<'item>> {
        let validation: Vec<_> = items.iter().map(|entry| (&entry.item, true)).collect();
        if !valid_items(self, &validation) {
            return Err(TabLabelFitError::InvalidItems);
        }

        let scale = usable_label_scale(self.text_scale);
        let typography = label_typography(scale);
        let widths: Vec<_> = items
            .iter()
            .map(|entry| {
                let has_icon = entry.item.icon.is_some();
                let icon = if has_icon && self.kind == TabBarKind::Secondary {
                    ICON_SIZE + INLINE_ICON_GAP
                } else {
                    0.
                };
                let badge = if entry.badge != BadgeContent::Hidden
                    && (!has_icon || self.kind == TabBarKind::Secondary)
                {
                    entry.badge.inline_width(scale, fonts).ceil() + INLINE_BADGE_GAP
                } else {
                    0.
                };
                2. * self.cell_padding(has_icon, true) + icon + badge
            })
            .collect();
        let mut first_unfit = |cell_width: f32| {
            items.iter().zip(&widths).find_map(|(entry, reserved)| {
                let item = &entry.item;
                if item.is_icon_only() {
                    return None;
                }
                let label_width = cell_width.floor() - reserved;
                if label_width <= 0. {
                    return Some(item.id);
                }
                let (width, height) =
                    fonts.measure_text(item.label, &typography, Some(label_width));
                let fits =
                    width <= label_width && height <= (2. * typography.line_height_px()).ceil();
                (!fits).then_some(item.id)
            })
        };
        let fixed = self.available_width / items.len() as f32;
        if self.layout == TabBarLayout::Fixed && fixed >= MIN_TARGET && first_unfit(fixed).is_none()
        {
            return Ok(self);
        }
        if let Some(id) = first_unfit(self.available_width) {
            return Err(TabLabelFitError::LabelNeedsMoreRoom(id));
        }
        self.layout = TabBarLayout::Scrollable;
        Ok(self)
    }

    fn cell_padding(self, has_icon: bool, has_badge_slot: bool) -> f32 {
        if has_icon
            && has_badge_slot
            && self.kind == TabBarKind::Primary
            && usable_label_scale(self.text_scale) <= 1.
        {
            // At the default scale the extra space above the icon fits in 64 dp.
            STACKED_BADGE_PADDING
        } else {
            CELL_PADDING
        }
    }
}

/// Where Tab goes after leaving the single tab bar entry stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabPanelEntry {
    /// Put the panel itself in the Tab order when it starts with static content.
    #[default]
    Panel,
    /// Let eligible controls in the panel receive Tab directly.
    Contents,
}

impl Theme {
    /// Build a named Material tab bar with one caller-controlled selection.
    ///
    /// Keep the motion controller across frames and apply this view's
    /// [TabBarInput] messages to it. Call [TabBarMotion::advance] on frames.
    /// Build only the active panel with [Self::tab_panel] next to the bar.
    /// Return `None` for invalid keys, missing choices, and fixed layouts
    /// that cannot assign a 48 dp target to every choice. Allow extra height
    /// for labels which wrap at the caller's text scale.
    pub fn tab_bar<'a, M>(
        &self,
        options: TabBarOptions<'a>,
        items: impl IntoIterator<Item = TabItem<'a, M>>,
        motion: &TabBarMotion,
        on_input: impl Fn(TabBarInput) -> M + 'static,
    ) -> Option<View<M>> {
        self.tab_bar_with_display_contrast(
            options,
            items,
            motion,
            on_input,
            DisplayContrast::Normal,
        )
    }

    /// Build a Material tab bar using the host's disabled text color when
    /// Forced Colors provides one. Other states keep the normal tab palette.
    /// The existing builder keeps its authored disabled ink.
    pub fn tab_bar_with_display_contrast<'a, M>(
        &self,
        options: TabBarOptions<'a>,
        items: impl IntoIterator<Item = TabItem<'a, M>>,
        motion: &TabBarMotion,
        on_input: impl Fn(TabBarInput) -> M + 'static,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        let items: Vec<_> = items.into_iter().collect();
        let validation: Vec<_> = items.iter().map(|item| (item, false)).collect();
        if !valid_items(options, &validation) {
            return None;
        }
        let entries = items.into_iter().map(|item| (item, None)).collect();
        self.build_tab_bar(
            options,
            entries,
            motion,
            on_input,
            forced_disabled_text(contrast),
        )
    }

    /// Build a Material tab bar with optional decorative badges.
    ///
    /// Keep `item.name` as the tab's single localized accessible name. Add
    /// the badge meaning there when it should be announced. Primary icon tabs
    /// place the badge over the artwork. Text-only Primary tabs keep the label
    /// centered and place the badge beside it with a 4 dp gap. Secondary tabs
    /// place it after the label with a 4 dp gap. Hidden badges keep the original
    /// layout.
    pub fn tab_bar_with_badges<'a, M>(
        &self,
        options: TabBarOptions<'a>,
        items: impl IntoIterator<Item = BadgedTabItem<'a, M>>,
        motion: &TabBarMotion,
        on_input: impl Fn(TabBarInput) -> M + 'static,
    ) -> Option<View<M>> {
        self.tab_bar_with_badges_and_display_contrast(
            options,
            items,
            motion,
            on_input,
            DisplayContrast::Normal,
        )
    }

    /// Build badged tabs using the host's disabled text color when Forced
    /// Colors provides one. Badge names and all other tab colors stay caller
    /// and theme controlled. The legacy badged builder is unchanged.
    pub fn tab_bar_with_badges_and_display_contrast<'a, M>(
        &self,
        options: TabBarOptions<'a>,
        items: impl IntoIterator<Item = BadgedTabItem<'a, M>>,
        motion: &TabBarMotion,
        on_input: impl Fn(TabBarInput) -> M + 'static,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        let items: Vec<_> = items.into_iter().collect();
        let validation: Vec<_> = items.iter().map(|entry| (&entry.item, true)).collect();
        if !valid_items(options, &validation) {
            return None;
        }
        let entries = items
            .into_iter()
            .map(|item| (item.item, Some(item.badge)))
            .collect();
        self.build_tab_bar(
            options,
            entries,
            motion,
            on_input,
            forced_disabled_text(contrast),
        )
    }

    fn build_tab_bar<'a, M>(
        &self,
        options: TabBarOptions<'a>,
        items: Vec<(TabItem<'a, M>, Option<BadgeContent<'a>>)>,
        motion: &TabBarMotion,
        on_input: impl Fn(TabBarInput) -> M + 'static,
        disabled_text: Option<Color>,
    ) -> Option<View<M>> {
        let width = options.available_width;
        let scrollable = options.layout == TabBarLayout::Scrollable;
        let fixed_width = width / items.len() as f32;
        let base_tab_height = self.density.scale_height(
            surface_material_tokens::components::tabs::HEIGHT,
            surface_material_tokens::components::tabs::MIN_VISUAL_HEIGHT,
        );
        let tab_min_target = self.hit_target_size(base_tab_height, self.density);
        if !scrollable && fixed_width < tab_min_target {
            return None;
        }
        let has_labeled_icon = items
            .iter()
            .any(|(item, _)| item.icon.is_some() && !item.label.is_empty());
        let strip_height = if has_labeled_icon && options.kind == TabBarKind::Primary {
            let icon_label_height = self.density.scale_height(
                surface_material_tokens::components::tabs::ICON_LABEL_HEIGHT,
                surface_material_tokens::components::tabs::ICON_LABEL_MIN_VISUAL_HEIGHT,
            );
            self.hit_target_size(icon_label_height, self.density)
        } else {
            tab_min_target
        };
        let mut strip_children = Vec::with_capacity(items.len() + 3);
        if scrollable {
            strip_children.push(spacer());
        }
        for (item, badge) in items {
            strip_children.push(self.tab_cell(
                options,
                item,
                badge,
                motion,
                (fixed_width, strip_height),
                disabled_text,
            ));
        }
        if scrollable {
            strip_children.push(spacer());
        }
        strip_children.push(
            View::new(
                Node::new(Role::Group, "")
                    .id(member(options.id, "indicator"))
                    .styled(bottom_overlay(
                        options.kind.indicator_height(),
                        DIVIDER_HEIGHT,
                    )),
            )
            .paint_fill_contour(motion.painter(options.kind, self.colors.primary))
            .without_interaction(None),
        );
        let mut strip_style = Style::row().align(Align::Stretch);
        strip_style.min_width = width;
        if !scrollable {
            strip_style.width = Length::Px(width);
        }
        let strip = View::new(logical_node(
            Node::new(Role::Group, "")
                .id(member(options.id, "strip"))
                .styled(strip_style),
            options.direction,
        ))
        .children(strip_children)
        .roving_retained_layout(Roving::horizontal(
            options.activation == TabActivation::Automatic,
        ));
        let scroll = View::new(
            Node::new(Role::Group, "")
                .id(member(options.id, "scroll"))
                .styled(
                    Style::column()
                        .align(Align::Start)
                        .width(Length::Px(width))
                        .clip(true),
                ),
        )
        .children([strip]);
        let scroll = if scrollable {
            scroll
                .accessibility_scroll_pages()
                .on_horizontal_drag(motion.drag_session(), move |drag| {
                    on_input(TabBarInput::Drag(drag))
                })
        } else {
            scroll
        };
        let divider = View::new(
            Node::new(Role::Group, "")
                .id(member(options.id, "divider"))
                .styled(bottom_overlay(DIVIDER_HEIGHT, 0.).background(self.colors.outline_variant)),
        )
        .without_interaction(None);
        Some(
            View::new(
                Node::new(Role::TabList, options.name)
                    .id(options.id)
                    .styled(
                        Style::column()
                            .width(Length::Px(width))
                            .background(self.colors.surface),
                    ),
            )
            .children([scroll, divider]),
        )
    }

    /// Mount the active content beside its tab bar. The tab supplies the
    /// panel's accessible name. Style the content in its supplied view.
    pub fn tab_panel<M>(
        &self,
        id: &str,
        tablist_id: &str,
        tab_id: &str,
        entry: TabPanelEntry,
        content: View<M>,
    ) -> View<M> {
        let panel = Node::new(Role::Group, "")
            .id(id)
            .tab_panel_labelled_by(tablist_id, tab_id)
            .styled(Style::column().width(Length::Percent(1.)))
            .focus_color(self.colors.secondary)
            .focus_outline_width(3.);
        let panel = match entry {
            TabPanelEntry::Panel => panel.tab_index(0),
            TabPanelEntry::Contents => panel,
        };
        View::new(panel).children([content])
    }

    fn tab_cell<M>(
        &self,
        options: TabBarOptions<'_>,
        item: TabItem<'_, M>,
        badge: Option<BadgeContent<'_>>,
        motion: &TabBarMotion,
        cell_size: (f32, f32),
        disabled_text: Option<Color>,
    ) -> View<M> {
        let (fixed_width, strip_height) = cell_size;
        let selected = options.selected == Some(item.id);
        let name = item
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(item.label);
        let on = if options.kind == TabBarKind::Primary {
            self.colors.primary
        } else {
            self.colors.on_surface
        };
        let ink = if item.disabled {
            disabled_text.unwrap_or_else(|| with_alpha(self.colors.on_surface, 97))
        } else if selected {
            on
        } else if motion.is_interacting(item.id) {
            self.colors.on_surface
        } else {
            self.colors.on_surface_variant
        };
        let layer = if selected { on } else { self.colors.on_surface };
        let content = tab_content(self, options, &item, ink, badge);
        let mut style = Style::column()
            .padding(options.cell_padding(item.icon.is_some(), badge.is_some()))
            .align(Align::Center)
            .justify(Align::Center)
            .state_layer(layer);
        style.min_height = strip_height;
        match options.layout {
            TabBarLayout::Fixed => style.width = Length::Px(fixed_width),
            TabBarLayout::Scrollable => {
                style.min_width = SCROLL_CELL_MIN.min(options.available_width);
                style.max_width = Length::Px(options.available_width);
            }
        }
        // Leave room for the selection indicator beneath a focused active tab.
        let focus_bottom = if selected {
            options.kind.indicator_height() + FOCUS_WIDTH
        } else {
            DIVIDER_HEIGHT
        };
        let focus_outline = View::new(
            Node::new(Role::Group, "")
                .id(member(item.id, "focus-ring"))
                .styled(
                    Style::column()
                        .corners(Corners::all(FOCUS_RADIUS))
                        .absolute(Insets {
                            bottom: Length::Px(focus_bottom),
                            ..Insets::all(0.)
                        }),
                )
                .focus_outline_from_parent()
                .focus_color(self.colors.secondary)
                .focus_outline_width(FOCUS_WIDTH),
        )
        .without_interaction(None);
        let tab = Node::new(Role::Tab, name)
            .id(item.id)
            .tab_controls(item.panel_id)
            .selected(selected)
            .disabled(item.disabled)
            .styled(style)
            .focus_color(Color::TRANSPARENT)
            .state_layer_alphas(HOVER_ALPHA, INTERACTION_ALPHA, INTERACTION_ALPHA);
        let tab = if item.disabled {
            View::new(tab)
        } else {
            View::new(tab.press_state_layer_ink(on).press_ripple_on_focusable())
                .focus_on_pointer_release()
                .cursor(CursorStyle::Pointer)
        }
        .children([content, focus_outline]);
        if item.disabled {
            tab
        } else {
            let tab = tab.protect_composition_on_press();
            let tab = if options.layout == TabBarLayout::Scrollable {
                tab.accessibility_scroll_into_view()
            } else {
                tab
            };
            if selected {
                tab
            } else {
                tab.on_press(item.on_select)
                    .accessible_activation()
                    .suppress_repeated_activation()
            }
        }
    }
}

fn tab_content<M>(
    theme: &Theme,
    options: TabBarOptions<'_>,
    item: &TabItem<'_, M>,
    ink: Color,
    badge: Option<BadgeContent<'_>>,
) -> View<M> {
    let typography = label_typography(usable_label_scale(options.text_scale));
    let label = View::new(
        Node::new(Role::Text, "")
            .id(member(item.id, "label"))
            .text(item.label)
            .text_alignment(TextAlignment::Center)
            .styled(Style::column().with_text_style(typography).foreground(ink))
            .text_scaling(TextScaling::Fixed)
            .shrink_to_fit_width(),
    );
    let has_primary_icon = options.kind == TabBarKind::Primary && item.icon.is_some();
    let mut icon = item.icon.as_ref().map(|icon| {
        View::new(
            Node::new(Role::Group, "")
                .id(member(item.id, "icon"))
                .styled(
                    Style::column()
                        .width(Length::Px(ICON_SIZE))
                        .height(Length::Px(ICON_SIZE)),
                )
                .fill_contour(
                    icon.contour_dp(ICON_SIZE, ink)
                        .expect("validated vector icon"),
                ),
        )
    });
    let badge_id = member(item.id, "badge");
    let badge_label = badge
        .filter(|content| *content != BadgeContent::Hidden)
        .and_then(BadgeContent::label);
    let inline_badge = (!has_primary_icon)
        .then(|| {
            badge
                .filter(|content| *content != BadgeContent::Hidden)
                .map(|_| {
                    theme
                        .badge::<M>(&badge_id, "", badge_label.as_deref())
                        .without_interaction(None)
                })
        })
        .flatten();
    if has_primary_icon {
        if let Some(content) = badge.filter(|content| *content != BadgeContent::Hidden) {
            icon = icon.map(|icon| {
                theme.tab_icon_badged_anchor(
                    icon,
                    &badge_id,
                    item.id,
                    content,
                    BadgedAnchorOptions {
                        direction: options.direction,
                        ..Default::default()
                    },
                )
            });
        }
    }
    if let Some(badge) = inline_badge {
        let mut style = Style::row().align(Align::Center).justify(Align::Center);
        style.max_width = Length::Percent(1.);
        let mut children = Vec::with_capacity(5);
        if let Some(icon) = icon {
            children.push(icon);
            if !item.is_icon_only() {
                children.push(spacer_width(INLINE_ICON_GAP));
            }
        }
        if !item.is_icon_only() {
            children.push(label);
        }
        if !item.is_icon_only() {
            children.push(spacer_width(INLINE_BADGE_GAP));
        }
        children.push(badge);
        let node = Node::new(Role::Group, "")
            .id(member(item.id, "content"))
            .styled(style)
            .shrink_to_fit_width();
        return View::new(logical_node(node, options.direction))
            .children(children)
            .without_interaction(None);
    }
    let needs_headroom = badge.is_some() && has_primary_icon;
    let large_badge = needs_headroom && usable_label_scale(options.text_scale) > 1.;
    let mut style = match options.kind {
        TabBarKind::Primary => Style::column().gap(if large_badge { 6. } else { 4. }),
        TabBarKind::Secondary => Style::row().gap(INLINE_ICON_GAP),
    };
    style.max_width = Length::Percent(1.);
    let node = Node::new(Role::Group, "")
        .id(member(item.id, "content"))
        .styled(style.align(Align::Center).justify(Align::Center))
        .shrink_to_fit_width();
    let headroom = needs_headroom
        .then(|| badge_headroom_with_minimum::<M>(0., if large_badge { 2. } else { 0. }))
        .into_iter();
    let children = headroom
        .chain(icon)
        .chain((!item.is_icon_only()).then_some(label));
    View::new(logical_node(node, options.direction))
        .children(children)
        .without_interaction(None)
}

fn usable_label_scale(scale: f32) -> f32 {
    if scale > 0. && (scale * 20.).is_finite() {
        scale
    } else {
        1.
    }
}

fn label_typography(scale: f32) -> TextStyle {
    typography::TITLE_SMALL.scaled(scale)
}

fn forced_disabled_text(contrast: DisplayContrast) -> Option<Color> {
    match contrast {
        DisplayContrast::Forced(colors) => colors.disabled_text,
        _ => None,
    }
}

fn valid_items<M>(options: TabBarOptions<'_>, items: &[(&TabItem<'_, M>, bool)]) -> bool {
    if options.id.trim().is_empty()
        || options.name.trim().is_empty()
        || !options.available_width.is_finite()
        || options.available_width < MIN_TARGET
        || items.is_empty()
        || options
            .selected
            .is_some_and(|id| !items.iter().any(|(item, _)| item.id == id))
    {
        return false;
    }
    let mut keys: BTreeSet<_> = ["scroll", "strip", "divider", "indicator"]
        .into_iter()
        .map(|suffix| member(options.id, suffix))
        .chain([options.id.to_owned()])
        .collect();
    items.iter().all(|(item, reserve_badge_id)| {
        !item.id.trim().is_empty()
            && !item.panel_id.trim().is_empty()
            && ((!item.label.trim().is_empty())
                || (item.label.is_empty()
                    && item.name.is_some_and(|name| !name.trim().is_empty())
                    && item.icon.is_some()))
            && keys.insert(item.id.to_owned())
            && keys.insert(item.panel_id.to_owned())
            && ["content", "label", "focus-ring"]
                .into_iter()
                .chain(item.icon.as_ref().map(|_| "icon"))
                .chain(reserve_badge_id.then_some("badge"))
                .all(|suffix| keys.insert(member(item.id, suffix)))
    })
}

fn spacer<M>() -> View<M> {
    View::new(Node::new(Role::Group, "").styled(Style::column().width(Length::Px(SCROLL_EDGE))))
        .without_interaction(None)
}

fn spacer_width<M>(width: f32) -> View<M> {
    View::new(Node::new(Role::Group, "").styled(Style::row().width(Length::Px(width))))
        .without_interaction(None)
}

fn with_alpha(color: Color, alpha: u8) -> Color {
    Color(color.0, color.1, color.2, alpha.min(color.3))
}

fn logical_node(node: Node, direction: LayoutDirection) -> Node {
    match direction {
        LayoutDirection::LeftToRight => node,
        LayoutDirection::RightToLeft => node.reverse_row(),
    }
}

fn bottom_overlay(height: f32, bottom: f32) -> Style {
    Style::column().height(Length::Px(height)).absolute(Insets {
        left: Length::Px(0.),
        right: Length::Px(0.),
        bottom: Length::Px(bottom),
        ..Insets::default()
    })
}

fn member(id: &str, suffix: &str) -> String {
    format!("{id}-{suffix}")
}
