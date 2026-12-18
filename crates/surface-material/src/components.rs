use crate::{
    badge::badge_headroom,
    fab::{FOCUS_GAP, FOCUS_WIDTH},
    flexible_navigation_bar::indicator_lane,
    motion::STATE_CHANGE,
    shape::{self, LayoutDirection},
    tokens::blend,
    typography,
    vector_icon::VectorIconSize,
    BadgeBoundary, BadgeContent, BadgedAnchorOptions, Elevation, NavigationBarMotion, Theme,
    VectorIcon,
};
use surface::{
    Align, Color, Corners, Edges, Insets, Length, Node, RangeValue, Role, Style, TextAlignment,
    TextScaling,
};
use surface_app::{CursorStyle, DisplayContrast, Roving, SystemContrastColors, View};

#[derive(Clone, Copy, Debug)]
pub enum ButtonKind {
    Filled,
    Tonal,
    Outlined,
    Text,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ChoiceState {
    pub selected: bool,
    pub disabled: bool,
}

/// App-controlled destination with separate visible and accessible labels.
pub struct NavigationRailItem<'a, M> {
    pub id: &'a str,
    pub label: &'a str,
    /// A blank accessible name uses the visible label.
    pub accessible_name: &'a str,
    pub icon: &'a VectorIcon,
    pub state: ChoiceState,
    pub message: M,
}

impl<'a, M> NavigationRailItem<'a, M> {
    pub(crate) fn name(&self) -> &'a str {
        if self.accessible_name.trim().is_empty() {
            self.label
        } else {
            self.accessible_name
        }
    }
}

/// Artwork for a bottom navigation destination with a badge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NavigationBarIcon<'a> {
    Glyph(&'a str),
    Vector(&'a VectorIcon),
}

/// App-controlled bottom navigation destination with badge content.
pub struct BadgedNavigationBarItem<'a, M> {
    pub id: &'a str,
    /// The visible destination label.
    pub label: &'a str,
    /// Include the full localized badge meaning. A blank name uses the label.
    pub accessible_name: &'a str,
    pub icon: NavigationBarIcon<'a>,
    pub badge: BadgeContent<'a>,
    pub state: ChoiceState,
    /// Match the direction of the containing navigation bar.
    pub direction: LayoutDirection,
    pub message: M,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckValue {
    Unchecked,
    Checked,
    Mixed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentPosition {
    First,
    Middle,
    Last,
    Only,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconButtonKind {
    Standard,
    Filled,
    Tonal,
    Outlined,
}
#[derive(Clone, Copy, Debug)]
pub enum ChipKind {
    Assist,
    Suggestion,
    Filter,
    Input,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DividerKind {
    Full,
    Inset,
    MiddleInset,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FabSize {
    Small,
    Regular,
    Large,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    Elevated,
    Filled,
    Outlined,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FabColor {
    Surface,
    Primary,
    Secondary,
    Tertiary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadingKind {
    Default,
    Contained,
}

/// Labels at the two sizes Material names map to their type roles. Any other
/// size stays a plain size-only style, like the checkbox mark glyph.
fn label<M>(text: &str, color: Color, size: f32) -> View<M> {
    let style = if size == 14. {
        Style::default().with_text_style(typography::LABEL_LARGE)
    } else if size == 16. {
        Style::default().with_text_style(typography::BODY_LARGE)
    } else {
        Style::default().font_size(size)
    };
    View::new(
        Node::new(Role::Text, text)
            .text(text)
            .styled(style.foreground(color)),
    )
}
/// The navigation-bar destination label, at the Material LABEL_MEDIUM role.
/// Kept apart from `label`: the checkbox mark also uses a 12 dp size-only style.
fn nav_label<M>(text: &str, color: Color) -> View<M> {
    View::new(
        Node::new(Role::Text, text).text(text).styled(
            Style::default()
                .with_text_style(typography::LABEL_MEDIUM)
                .foreground(color),
        ),
    )
}
fn box_view<M>(style: Style) -> View<M> {
    View::new(Node::new(Role::Group, "").styled(style))
}

fn navigation_inks(theme: &Theme, state: ChoiceState) -> (Color, Color) {
    if state.disabled {
        (theme.outline, theme.outline)
    } else if state.selected {
        (theme.colors.on_secondary_container, theme.colors.on_surface)
    } else {
        (
            theme.colors.on_surface_variant,
            theme.colors.on_surface_variant,
        )
    }
}

const NAVIGATION_INDICATOR_HEIGHT: f32 = 32.;

pub(crate) fn navigation_indicator(theme: &Theme, width: f32, selected: bool) -> Style {
    Style::row()
        .align(Align::Center)
        .justify(Align::Center)
        .width(Length::Px(width))
        .height(Length::Px(NAVIGATION_INDICATOR_HEIGHT))
        .corners(shape::FULL)
        .background(if selected {
            theme.colors.secondary_container
        } else {
            Color::TRANSPARENT
        })
        .transition(STATE_CHANGE)
}

fn navigation_item_style(theme: &Theme, label_color: Color, height: f32) -> Style {
    Style::column()
        .align(Align::Center)
        .justify(Align::Center)
        .gap(4.)
        .height(Length::Px(height))
        .foreground(theme.primary)
        .state_layer(label_color)
}
fn segment_corners(position: SegmentPosition) -> Corners {
    match position {
        SegmentPosition::First => Corners::start(20.),
        SegmentPosition::Last => Corners::end(20.),
        SegmentPosition::Middle => shape::NONE,
        SegmentPosition::Only => shape::FULL,
    }
}
fn offset(left: Length, top: Length) -> Insets {
    Insets {
        left,
        top,
        ..Default::default()
    }
}

impl Theme {
    pub fn button_with<M>(
        &self,
        id: &str,
        text: &str,
        kind: ButtonKind,
        disabled: bool,
        message: M,
    ) -> View<M> {
        self.button_with_optional(id, text, kind, disabled, Some(message))
    }

    pub(crate) fn button_with_optional<M>(
        &self,
        id: &str,
        text: &str,
        kind: ButtonKind,
        disabled: bool,
        message: Option<M>,
    ) -> View<M> {
        let (background, foreground) = match kind {
            ButtonKind::Filled => (self.primary, self.on_primary),
            ButtonKind::Tonal => (self.tonal, self.on_tonal),
            ButtonKind::Outlined | ButtonKind::Text => (Color::TRANSPARENT, self.primary),
        };
        let visual_height = self.density.scale_height(
            surface_material_tokens::components::button::BASELINE_MIN_HEIGHT,
            surface_material_tokens::components::button::MIN_VISUAL_HEIGHT,
        );
        let touch_height = self.hit_target_size(visual_height, self.density);
        let vertical_pad = ((touch_height - visual_height) / 2.).max(0.);
        let mut visual = Style::row()
            .align(Align::Center)
            .justify(Align::Center)
            .padding(self.density.scale_padding(8., 4.))
            .height(Length::Px(visual_height))
            .corners(shape::FULL)
            .state_layer(foreground)
            .background(if disabled { self.disabled } else { background })
            .transition(STATE_CHANGE);
        visual.grow = 1.;
        if matches!(kind, ButtonKind::Outlined) {
            visual = visual.border(1., self.outline);
        }
        let mut touch = Style::row()
            .padding(vertical_pad)
            .height(Length::Px(touch_height))
            .align(Align::Center)
            // The focus ring lands on this node. It follows the pill.
            .foreground(self.primary)
            .corners(shape::FULL);
        touch.min_width = if self.density == crate::Density::Standard {
            80.
        } else {
            touch_height.max(64.)
        };
        let view = View::new(
            Node::new(Role::Button, text)
                .id(id)
                .disabled(disabled)
                .styled(touch),
        )
        .children([box_view(visual).children([label(
            text,
            if disabled { self.outline } else { foreground },
            14.,
        )])]);
        let view = match message {
            Some(message) => view.on_press(message).suppress_repeated_activation(),
            None => view,
        };
        if disabled {
            view
        } else {
            view.cursor(CursorStyle::Pointer)
        }
    }
    /// A legacy floating action button with an accessible name and a short
    /// decorative text glyph. Use [Theme::expressive_fab] for a vector icon.
    #[allow(clippy::too_many_arguments)]
    pub fn fab<M>(
        &self,
        id: &str,
        name: &str,
        icon: &str,
        size: FabSize,
        color: FabColor,
        disabled: bool,
        message: M,
    ) -> View<M> {
        self.fab_with_display_contrast(
            id,
            name,
            icon,
            size,
            color,
            disabled,
            message,
            DisplayContrast::Normal,
        )
    }

    /// Build a legacy FAB using the host display contrast preference.
    #[allow(clippy::too_many_arguments)]
    pub fn fab_with_display_contrast<M>(
        &self,
        id: &str,
        name: &str,
        icon: &str,
        size: FabSize,
        color: FabColor,
        disabled: bool,
        message: M,
        contrast: DisplayContrast,
    ) -> View<M> {
        let forced = match contrast {
            DisplayContrast::Forced(colors) => Some(colors),
            _ => None,
        };
        let (container, corner, icon_size) = match size {
            FabSize::Small => (40., shape::MEDIUM, 24.),
            FabSize::Regular => (56., shape::LARGE, 24.),
            FabSize::Large => (96., shape::EXTRA_LARGE, 36.),
        };
        let (background, foreground) = match color {
            FabColor::Surface => (self.colors.surface_container_high, self.colors.primary),
            FabColor::Primary => (
                self.colors.primary_container,
                self.colors.on_primary_container,
            ),
            FabColor::Secondary => (
                self.colors.secondary_container,
                self.colors.on_secondary_container,
            ),
            FabColor::Tertiary => (
                self.colors.tertiary_container,
                self.colors.on_tertiary_container,
            ),
        };
        let (background, foreground) = forced.map_or((background, foreground), |c| {
            (
                c.button.background,
                if disabled {
                    c.disabled_text
                        .unwrap_or_else(|| crate::fab::disabled_ink(c.button.foreground))
                } else {
                    c.button.foreground
                },
            )
        });
        let mut visual = Style::row()
            .align(Align::Center)
            .justify(Align::Center)
            .width(Length::Px(container))
            .height(Length::Px(container))
            .corners(corner)
            .state_layer(foreground)
            .background(if disabled && forced.is_none() {
                self.disabled
            } else {
                background
            })
            .transition(STATE_CHANGE);
        if let Some(c) = forced {
            if crate::fab::needs_edge(c) {
                visual = visual.border(2., crate::fab::edge_ink(c));
            }
        }
        // The touch target is at least 48 px, even for the small size.
        let touch_size = container.max(48.);
        let touch = Style::row()
            .align(Align::Center)
            .justify(Align::Center)
            .width(Length::Px(touch_size))
            .height(Length::Px(touch_size))
            // Keep the minimum touch target centered over the visual face.
            .foreground(self.primary)
            .corners(corner);
        let outset = FOCUS_GAP + FOCUS_WIDTH;
        let focus_style = Style::row()
            .width(Length::Px(container + 2. * outset))
            .height(Length::Px(container + 2. * outset))
            .absolute(Insets {
                left: Length::Px((touch_size - container) / 2. - outset),
                top: Length::Px((touch_size - container) / 2. - outset),
                ..Insets::default()
            })
            .corners(Corners::all(corner.top_left + outset));
        let focus = View::new(
            Node::new(Role::Group, "")
                .styled(focus_style)
                .focus_outline_from_parent()
                .focus_color(forced.map_or(self.colors.secondary, |c| c.canvas.foreground))
                .keyboard_focus_only()
                .focus_outline_width(FOCUS_WIDTH),
        )
        .without_interaction(None);
        // AndroidX FabPrimaryContainerTokens.kt at bacd394bc5be186756fbef533089f6bed368a526:
        // rest, focus and press use level 3;
        // hover uses level 4. Surface keeps disabled actions at level 0.
        let level = if disabled {
            Elevation::Level0
        } else {
            Elevation::Level3
        };
        let shadows = |level| {
            self.elevation(level).map(|mut shadow| {
                if forced.is_some() {
                    shadow.color = Color::TRANSPARENT;
                }
                shadow
            })
        };
        let mut face = Node::new(Role::Group, "")
            .styled(visual)
            .keyboard_focus_only()
            .state_layer_alphas(20, 26, 26)
            .box_shadows(shadows(level));
        if !disabled {
            face = face
                .interaction_box_shadows(
                    Some(shadows(Elevation::Level4)),
                    Some(shadows(Elevation::Level3)),
                    Some(shadows(Elevation::Level3)),
                )
                .interaction_box_shadows_from_parent();
        }
        let glyph_ink = if disabled && forced.is_none() {
            self.outline
        } else {
            foreground
        };
        let glyph = View::new(
            Node::new(Role::Text, icon)
                .text(icon)
                .text_scaling(TextScaling::Fixed)
                .styled(Style::default().font_size(icon_size).foreground(glyph_ink)),
        )
        .visual_overlay();
        let mut view = View::new(
            Node::new(Role::Button, name)
                .id(id)
                .disabled(disabled)
                .focus_color(Color::TRANSPARENT)
                .keyboard_focus_only()
                .press_ripple_to_first_child()
                .styled(touch),
        )
        .children([View::new(face).children([glyph]), focus])
        .on_press(message)
        .suppress_repeated_activation();
        if !disabled {
            view = view.cursor(CursorStyle::Pointer);
        }
        view
    }
    // The spec fixes this signature; the clippy gate needs the lint allowed here.
    #[allow(clippy::too_many_arguments)]
    pub fn icon_button<M>(
        &self,
        id: &str,
        name: &str,
        icon: &str,
        kind: IconButtonKind,
        selected: Option<bool>,
        disabled: bool,
        message: M,
    ) -> View<M> {
        self.icon_button_with_text_scaling(
            id,
            name,
            (icon, TextScaling::Fixed),
            kind,
            selected,
            disabled,
            message,
        )
    }

    /// Build a Baseline icon button with the host's forced colors when supplied.
    #[allow(clippy::too_many_arguments)]
    pub fn icon_button_with_display_contrast<M>(
        &self,
        id: &str,
        name: &str,
        icon: &str,
        kind: IconButtonKind,
        selected: Option<bool>,
        disabled: bool,
        contrast: DisplayContrast,
        message: M,
    ) -> View<M> {
        if let DisplayContrast::Forced(colors) = contrast {
            let theme = Self::from_forced_colors(
                (colors.canvas.background, colors.canvas.foreground),
                (colors.button.background, colors.button.foreground),
                self.is_dark,
            )
            .with_settings_from(self);
            theme.baseline_icon_button(
                id,
                name,
                (icon, TextScaling::Fixed),
                kind,
                selected,
                disabled,
                colors.disabled_text,
                message,
            )
        } else {
            self.icon_button(id, name, icon, kind, selected, disabled, message)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn icon_button_with_text_scaling<M>(
        &self,
        id: &str,
        name: &str,
        glyph: (&str, TextScaling),
        kind: IconButtonKind,
        selected: Option<bool>,
        disabled: bool,
        message: M,
    ) -> View<M> {
        self.baseline_icon_button(id, name, glyph, kind, selected, disabled, None, message)
    }

    #[allow(clippy::too_many_arguments)]
    fn baseline_icon_button<M>(
        &self,
        id: &str,
        name: &str,
        (icon, scaling): (&str, TextScaling),
        kind: IconButtonKind,
        selected: Option<bool>,
        disabled: bool,
        disabled_text: Option<Color>,
        message: M,
    ) -> View<M> {
        let on = selected == Some(true);
        let toggle = selected.is_some();
        let c = self.colors;
        let (background, foreground, bordered) = match (kind, toggle, on) {
            (IconButtonKind::Standard, _, true) => (Color::TRANSPARENT, c.primary, false),
            (IconButtonKind::Standard, _, false) => {
                (Color::TRANSPARENT, c.on_surface_variant, false)
            }
            (IconButtonKind::Filled, true, false) => {
                (c.surface_container_highest, c.primary, false)
            }
            (IconButtonKind::Filled, _, _) => (c.primary, c.on_primary, false),
            (IconButtonKind::Tonal, true, false) => {
                (c.surface_container_highest, c.on_surface_variant, false)
            }
            (IconButtonKind::Tonal, _, _) => {
                (c.secondary_container, c.on_secondary_container, false)
            }
            (IconButtonKind::Outlined, _, true) => (c.inverse_surface, c.inverse_on_surface, false),
            (IconButtonKind::Outlined, _, false) => {
                (Color::TRANSPARENT, c.on_surface_variant, true)
            }
        };
        let Color(r, g, b, _) = c.on_surface;
        let disabled_fill = Color(r, g, b, 31);
        let mut visual = Style::row()
            .align(Align::Center)
            .justify(Align::Center)
            .width(Length::Px(40.))
            .height(Length::Px(40.))
            .corners(shape::FULL)
            .state_layer(if disabled {
                Color::TRANSPARENT
            } else {
                foreground
            })
            .background(if disabled && background != Color::TRANSPARENT {
                disabled_fill
            } else {
                background
            })
            .transition(STATE_CHANGE);
        if bordered {
            let outline = if disabled {
                disabled_text.unwrap_or(disabled_fill)
            } else {
                self.outline
            };
            visual = visual.border(1., outline);
        }
        let touch = Style::row()
            .width(Length::Px(48.))
            .height(Length::Px(48.))
            .align(Align::Center)
            .justify(Align::Center);
        let focus_alpha = if kind == IconButtonKind::Outlined {
            20
        } else {
            26
        };
        let mut face = Node::new(Role::Group, "")
            .styled(visual)
            .keyboard_focus_only()
            .state_layer_alphas(20, focus_alpha, 26);
        if bordered && !disabled {
            face = face.press_state_layer_ink(c.on_surface);
        }
        let face = View::new(face).without_interaction(None);
        let focus = View::new(
            Node::new(Role::Group, "")
                .styled(
                    Style::row()
                        .width(Length::Px(50.))
                        .height(Length::Px(50.))
                        .corners(shape::FULL)
                        .absolute(Insets {
                            left: Length::Px(-1.),
                            top: Length::Px(-1.),
                            ..Insets::default()
                        }),
                )
                .focus_outline_from_parent()
                .keyboard_focus_only()
                .focus_color(c.secondary)
                .focus_outline_width(3.),
        )
        .without_interaction(None);
        let mut node = Node::new(Role::Button, name)
            .id(id)
            .disabled(disabled)
            .focus_color(Color::TRANSPARENT)
            .keyboard_focus_only()
            .press_ripple_to_first_child()
            .styled(touch);
        if let Some(v) = selected {
            node = node.selected(v).checked(v);
        }
        let ink = if disabled {
            disabled_text.unwrap_or(Color(r, g, b, 97))
        } else {
            foreground
        };
        let mut symbol = Node::new(Role::Text, icon)
            .text(icon)
            .text_scaling(scaling)
            .styled(Style::default().font_size(24.).foreground(ink));
        if bordered && !disabled {
            symbol = symbol.foreground_from_parent_press_layer();
        }
        let view = View::new(node).children([face.children([View::new(symbol)]), focus]);
        if disabled {
            view
        } else {
            view.on_press(message)
                .accessible_activation()
                .accessibility_scroll_into_view()
                .suppress_repeated_activation()
                .cursor(CursorStyle::Pointer)
        }
    }

    pub fn checkbox_with<M>(
        &self,
        id: &str,
        text: &str,
        value: CheckValue,
        disabled: bool,
        message: M,
    ) -> View<M> {
        let checked = value != CheckValue::Unchecked;
        let color = if disabled { self.outline } else { self.primary };
        let mark = match value {
            CheckValue::Checked => "✓",
            CheckValue::Mixed => "−",
            _ => "",
        };
        let visual = Style::row()
            .align(Align::Center)
            .justify(Align::Center)
            .width(Length::Px(20.))
            .height(Length::Px(20.))
            // CheckboxTokens ContainerShape is 2dp.
            .corners(Corners::all(2.))
            .border(2., color)
            .background(if checked { color } else { Color::TRANSPARENT })
            .transition(STATE_CHANGE);
        View::new(
            Node::new(Role::Checkbox, text)
                .id(id)
                .checked(checked)
                .mixed(value == CheckValue::Mixed)
                .disabled(disabled)
                .styled(self.selection_style()),
        )
        .children([
            box_view(visual).children([label(mark, self.on_primary, 12.)]),
            label(text, self.on_container, 16.),
        ])
        .on_press(message)
        .suppress_repeated_activation()
    }
    pub fn radio<M>(&self, id: &str, text: &str, state: ChoiceState, message: M) -> View<M> {
        let ring = if state.disabled {
            self.outline
        } else if state.selected {
            self.primary
        } else {
            self.colors.on_surface_variant
        };
        let dot = if state.disabled {
            self.outline
        } else {
            self.primary
        };
        let label_color = if state.disabled {
            self.outline
        } else {
            self.on_container
        };
        View::new(
            Node::new(Role::Radio, text)
                .id(id)
                .checked(state.selected)
                .disabled(state.disabled)
                .styled(self.selection_style()),
        )
        .children([
            box_view(
                Style::default()
                    .width(Length::Px(20.))
                    .height(Length::Px(20.))
                    .padding(5.)
                    .corners(shape::FULL)
                    .border(2., ring)
                    .transition(STATE_CHANGE),
            )
            .children([box_view(
                Style::default()
                    .width(Length::Px(10.))
                    .height(Length::Px(10.))
                    .corners(shape::FULL)
                    .background(if state.selected {
                        dot
                    } else {
                        Color::TRANSPARENT
                    })
                    .transition(STATE_CHANGE),
            )]),
            label(text, label_color, 16.),
        ])
        .on_press(message)
        .suppress_repeated_activation()
    }
    pub fn radio_group<M>(
        &self,
        id: &str,
        name: &str,
        children: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        View::new(
            Node::new(Role::RadioGroup, name)
                .id(id)
                .styled(Style::column().gap(4.)),
        )
        .children(children)
        .roving(Roving::vertical(true))
    }
    pub fn switch<M>(&self, id: &str, text: &str, state: ChoiceState, message: M) -> View<M> {
        use crate::switch::{OFF_DIAMETER, ON_DIAMETER, OUTLINE, TRACK_HEIGHT, TRACK_WIDTH};

        let mut colors = self.switch_colors(state, false, None);
        // This convenience builder also honors Theme's top-level overrides.
        if !state.disabled {
            (colors.track, colors.outline, colors.handle) = if state.selected {
                (self.primary, Color::TRANSPARENT, self.on_primary)
            } else {
                (self.input_container, self.outline, self.outline)
            };
        }
        let diameter = if state.selected {
            ON_DIAMETER
        } else {
            OFF_DIAMETER
        };
        let track = Style::row()
            .width(Length::Px(TRACK_WIDTH))
            .height(Length::Px(TRACK_HEIGHT))
            .padding((TRACK_HEIGHT - diameter) * 0.5)
            .align(Align::Center)
            .justify(if state.selected {
                Align::End
            } else {
                Align::Start
            })
            .corners(shape::FULL)
            .border(OUTLINE, colors.outline)
            .background(colors.track)
            .transition(STATE_CHANGE);
        View::new(
            Node::new(Role::Switch, text)
                .id(id)
                .checked(state.selected)
                .disabled(state.disabled)
                .styled(self.selection_style()),
        )
        .children([
            box_view(track).children([box_view(
                Style::default()
                    .width(Length::Px(diameter))
                    .height(Length::Px(diameter))
                    .corners(shape::FULL)
                    .background(colors.handle)
                    .transition(STATE_CHANGE),
            )]),
            label(text, self.on_container, 16.),
        ])
        .on_press(message)
        .suppress_repeated_activation()
    }
    fn selection_style(&self) -> Style {
        let visual_row = self.density.scale_height(
            surface_material_tokens::components::checkbox::ROW_HEIGHT,
            surface_material_tokens::components::checkbox::MIN_VISUAL_HEIGHT,
        );
        let mut style = Style::row()
            .padding(self.density.scale_padding(12., 6.))
            .gap(12.)
            .align(Align::Center)
            .foreground(self.primary);
        style.min_height = self.hit_target_size(visual_row, self.density);
        style
    }
    pub fn segmented_button<M>(
        &self,
        id: &str,
        text: &str,
        state: ChoiceState,
        message: M,
    ) -> View<M> {
        self.choice(id, text, state, Role::Button, message)
    }
    pub fn segmented_buttons<M>(
        &self,
        id: &str,
        name: &str,
        children: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        View::new(
            Node::new(Role::Group, name)
                .id(id)
                .styled(Style::row().gap(0.).wrap(true)),
        )
        .children(children)
        .roving(Roving::horizontal(false))
    }
    pub fn segment<M>(
        &self,
        id: &str,
        text: &str,
        position: SegmentPosition,
        state: ChoiceState,
        message: M,
    ) -> View<M> {
        let (background, foreground) = if state.selected {
            (self.tonal, self.on_tonal)
        } else {
            (Color::TRANSPARENT, self.on_container)
        };
        let mut children = Vec::new();
        if state.selected {
            children.push(label("✓", foreground, 18.));
        }
        children.push(label(
            text,
            if state.disabled {
                self.outline
            } else {
                foreground
            },
            14.,
        ));
        View::new(
            Node::new(Role::Button, text)
                .id(id)
                .selected(state.selected)
                .disabled(state.disabled)
                .styled(
                    Style::row()
                        .padding(12.)
                        .height(Length::Px(40.))
                        .gap(8.)
                        .align(Align::Center)
                        .justify(Align::Center)
                        .background(if state.disabled {
                            self.disabled
                        } else {
                            background
                        })
                        .foreground(self.primary)
                        .state_layer(foreground)
                        .border(1., self.outline)
                        .corners(segment_corners(position))
                        .transition(STATE_CHANGE),
                ),
        )
        .children(children)
        .on_press(message)
        .suppress_repeated_activation()
    }

    fn choice<M>(
        &self,
        id: &str,
        text: &str,
        state: ChoiceState,
        role: Role,
        message: M,
    ) -> View<M> {
        let (background, foreground) = if state.selected {
            (self.tonal, self.on_tonal)
        } else {
            (Color::TRANSPARENT, self.on_container)
        };
        View::new(
            Node::new(role, text)
                .id(id)
                .selected(state.selected)
                .disabled(state.disabled)
                .styled(
                    Style::row()
                        .padding(12.)
                        .height(Length::Px(48.))
                        .align(Align::Center)
                        .justify(Align::Center)
                        .background(if state.disabled {
                            self.disabled
                        } else {
                            background
                        })
                        .foreground(self.primary)
                        .state_layer(foreground)
                        .border(1., self.outline)
                        .corners(shape::FULL)
                        .transition(STATE_CHANGE),
                ),
        )
        .children([label(text, foreground, 14.)])
        .on_press(message)
        .suppress_repeated_activation()
    }
    pub fn tab<M>(&self, id: &str, text: &str, state: ChoiceState, message: M) -> View<M> {
        let foreground = if state.disabled {
            self.outline
        } else if state.selected {
            self.primary
        } else {
            self.colors.on_surface_variant
        };
        let mut children = vec![label(text, foreground, 14.)];
        if state.selected {
            children.push(box_view(
                Style::default()
                    .height(Length::Px(3.))
                    // PrimaryNavigationTabTokens ActiveIndicatorShape is 3dp.
                    .corners(Corners::all(3.))
                    .background(self.primary)
                    .transition(STATE_CHANGE)
                    .absolute(Insets {
                        left: Length::Px(12.),
                        right: Length::Px(12.),
                        bottom: Length::Px(0.),
                        ..Default::default()
                    }),
            ));
        }
        View::new(
            Node::new(Role::Tab, text)
                .id(id)
                .state_layer_alphas(20, 26, 26)
                .selected(state.selected)
                .disabled(state.disabled)
                .styled(
                    Style::row()
                        .height(Length::Px(48.))
                        .padding(12.)
                        .align(Align::Center)
                        .justify(Align::Center)
                        .foreground(self.primary)
                        .state_layer(foreground),
                ),
        )
        .children(children)
        .on_press(message)
        .suppress_repeated_activation()
    }
    pub fn tabs<M>(
        &self,
        id: &str,
        name: &str,
        children: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        View::new(
            Node::new(Role::TabList, name)
                .id(id)
                .styled(Style::row().gap(4.).wrap(true)),
        )
        .children(children)
        .roving(Roving::horizontal(false))
    }
    /// Build a baseline destination with host colors and optional selected artwork.
    pub fn navigation_bar_destination_with_contrast<M>(
        &self,
        destination: crate::NavigationBarDestination<'_, M>,
        direction: LayoutDirection,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        self.navigation_bar_destination_impl(destination, direction, colors, None)
    }

    /// Build a baseline destination with retained indicator expansion.
    pub fn navigation_bar_destination_with_motion<M>(
        &self,
        destination: crate::NavigationBarDestination<'_, M>,
        direction: LayoutDirection,
        colors: Option<SystemContrastColors>,
        motion: &NavigationBarMotion,
    ) -> View<M> {
        self.navigation_bar_destination_impl(destination, direction, colors, Some(motion))
    }

    fn navigation_bar_destination_impl<M>(
        &self,
        destination: crate::NavigationBarDestination<'_, M>,
        direction: LayoutDirection,
        colors: Option<SystemContrastColors>,
        motion: Option<&NavigationBarMotion>,
    ) -> View<M> {
        let item = destination.item;
        let state = item.state;
        let (mut icon_ink, mut label_ink) = navigation_inks(self, state);
        if let Some(c) = colors {
            let ink = if state.disabled {
                c.disabled_text.unwrap_or(c.canvas.foreground)
            } else if state.selected {
                c.highlight.foreground
            } else {
                c.canvas.foreground
            };
            icon_ink = ink;
            label_ink = if state.disabled {
                ink
            } else {
                c.canvas.foreground
            };
        }
        let icon = if state.selected {
            destination.selected_icon.unwrap_or(item.icon)
        } else {
            item.icon
        };
        let interaction_ink = (colors.is_none() && !state.selected && !state.disabled)
            .then_some(self.colors.on_surface);
        let mut art =
            icon.view_with_interaction_ink(VectorIconSize::Dp24, icon_ink, interaction_ink);
        if let Some(badge) = destination.badge {
            art = self.navigation_badged_anchor(
                art,
                badge,
                BadgedAnchorOptions {
                    direction,
                    ..Default::default()
                },
                Some((item.id, BadgeBoundary::Owner)),
            );
        }
        let indicator_id = format!("{}-indicator", item.id);
        let fill = colors.map_or(
            if state.selected {
                self.colors.secondary_container
            } else {
                Color::TRANSPARENT
            },
            |c| {
                if state.selected {
                    c.highlight.background
                } else {
                    Color::TRANSPARENT
                }
            },
        );
        let lane = motion.map(|m| {
            crate::flexible_navigation_bar::indicator_lane(
                item.id,
                fill,
                m.progress_for(item.id, state.selected),
            )
        });
        let layer_ink = colors.map_or(self.colors.on_surface, |c| {
            if state.selected {
                c.highlight.foreground
            } else {
                c.canvas.foreground
            }
        });
        let mut indicator_style = navigation_indicator(self, 64., state.selected)
            .background(if motion.is_some() {
                Color::TRANSPARENT
            } else {
                fill
            })
            .state_layer(layer_ink);
        indicator_style.max_width = Length::Percent(1.);
        let indicator = View::new(
            Node::new(Role::Group, "")
                .id(&indicator_id)
                .styled(indicator_style)
                .keyboard_focus_only()
                .state_layer_alphas(20, 26, 26),
        )
        .children(lane.into_iter().chain([art]).chain(
            colors.filter(|_| state.disabled).map(|c| {
                crate::flexible_navigation_bar::disabled_cue(item.id, c.canvas.foreground)
            }),
        ))
        .without_interaction(None);
        let mut style = Style::column()
            .width(Length::Px(0.))
            .grow(1.)
            .align(Align::Center)
            .gap(4.);
        style.min_width = 48.;
        style.min_height = 80.;
        let node = Node::new(Role::Button, item.name())
            .id(item.id)
            .selected(state.selected)
            .disabled(state.disabled)
            .current_page(state.selected)
            .text_scaling(TextScaling::Expand)
            .shrink_to_fit_width()
            .focus_color(colors.map_or(self.colors.secondary, |c| c.canvas.foreground))
            .focus_outline_width(3.)
            .keyboard_focus_only()
            .styled(style);
        let node = if motion.is_some() {
            node.press_ripple_to_after(indicator_id, format!("{}-indicator-fill", item.id))
        } else {
            node.press_ripple_to(indicator_id)
        };
        let text_style = if state.selected {
            typography::LABEL_MEDIUM_EMPHASIZED
        } else {
            typography::LABEL_MEDIUM
        };
        let label = Node::new(Role::Text, "")
            .text(item.label)
            .text_alignment(TextAlignment::Center)
            .keyboard_focus_only()
            .styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .with_text_style(text_style)
                    .foreground(label_ink),
            );
        let label = if let Some(ink) = interaction_ink {
            label.foreground_on_parent_interaction(ink)
        } else {
            label
        };
        // The gaps next to these spaces give the 12 dp top and 16 dp
        // bottom insets while leaving 4 dp between artwork and label.
        let view = View::new(node).children([
            box_view(Style::default().height(Length::Px(8.))),
            indicator,
            View::new(label).without_interaction(None),
            box_view(Style::default().height(Length::Px(12.))),
        ]);
        if state.disabled {
            view
        } else {
            view.on_press(item.message)
                .suppress_repeated_activation()
                .accessible_activation()
                .cursor(CursorStyle::Pointer)
        }
    }

    /// Lay out baseline destinations with optional host Canvas colors.
    pub fn navigation_bar_with_contrast<M>(
        &self,
        id: &str,
        name: &str,
        direction: LayoutDirection,
        items: impl IntoIterator<Item = View<M>>,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        let mut style = Style::row()
            .align(Align::Stretch)
            .width(Length::Percent(1.))
            .background(colors.map_or(self.colors.surface_container, |c| c.canvas.background));
        style.min_height = 80.;
        let node = Node::new(Role::Navigation, name)
            .id(id)
            .text_scaling(TextScaling::Expand)
            .styled(style);
        let node = if direction == LayoutDirection::RightToLeft {
            node.reverse_row()
        } else {
            node
        };
        View::new(node).children(items)
    }

    pub fn navigation_bar_item<M>(
        &self,
        id: &str,
        name: &str,
        icon: &str,
        state: ChoiceState,
        message: M,
    ) -> View<M> {
        let (icon_color, label_color) = navigation_inks(self, state);
        let indicator = box_view(navigation_indicator(self, 64., state.selected))
            .children([label(icon, icon_color, 24.)]);
        View::new(
            Node::new(Role::Button, name)
                .id(id)
                .selected(state.selected)
                .disabled(state.disabled)
                .styled(navigation_item_style(self, label_color, 80.).grow(1.)),
        )
        .children([indicator, nav_label(name, label_color)])
        .on_press(message)
        .suppress_repeated_activation()
    }

    /// Build a bottom navigation destination with a 24 dp vector icon.
    pub fn navigation_bar_item_with_icon<M>(&self, item: NavigationRailItem<'_, M>) -> View<M> {
        self.navigation_bar_destination_with_artwork(
            item.id,
            item.label,
            item.name(),
            item.state,
            item.message,
            |ink, indicator_style| {
                box_view(indicator_style).children([item.icon.view(VectorIconSize::Dp24, ink)])
            },
        )
    }

    /// Place a badge on the top-trailing edge of a destination's 24 dp icon.
    ///
    /// Adding or removing the badge preserves focus, hit area, and flow size.
    /// Text badges overlap the artwork by 4 dp vertically. This leaves
    /// the icon visible. The destination can grow at larger text sizes.
    /// Use the clearance variant near a clipped edge.
    pub fn navigation_bar_item_with_badge<M>(
        &self,
        item: BadgedNavigationBarItem<'_, M>,
    ) -> View<M> {
        self.badged_navigation_bar_item(item, None)
    }

    /// Fit the measured badge inside the clip or visible destination.
    pub fn navigation_bar_item_with_badge_clearance<M>(
        &self,
        item: BadgedNavigationBarItem<'_, M>,
        boundary: BadgeBoundary,
    ) -> View<M> {
        self.badged_navigation_bar_item(item, Some(boundary))
    }

    fn badged_navigation_bar_item<M>(
        &self,
        item: BadgedNavigationBarItem<'_, M>,
        clearance: Option<BadgeBoundary>,
    ) -> View<M> {
        let name = if item.accessible_name.trim().is_empty() {
            item.label
        } else {
            item.accessible_name
        };
        self.navigation_bar_destination_with_artwork(
            item.id,
            item.label,
            name,
            item.state,
            item.message,
            |ink, indicator_style| {
                let size = VectorIconSize::Dp24.dp();
                let art = match item.icon {
                    NavigationBarIcon::Glyph(glyph) => box_view(
                        Style::row()
                            .width(Length::Px(size))
                            .height(Length::Px(size))
                            .align(Align::Center)
                            .justify(Align::Center)
                            .clip(true),
                    )
                    .children([View::new(
                        Node::new(Role::Group, "")
                            .text(glyph)
                            .text_scaling(TextScaling::Fixed)
                            .styled(
                                Style::default()
                                    .font_size(size)
                                    .line_height(size)
                                    .foreground(ink),
                            ),
                    )]),
                    NavigationBarIcon::Vector(icon) => icon.view(VectorIconSize::Dp24, ink),
                };
                let options = BadgedAnchorOptions {
                    direction: item.direction,
                    ..Default::default()
                };
                let anchor = self.navigation_badged_anchor(
                    art,
                    item.badge,
                    options,
                    clearance.map(|boundary| (item.id, boundary)),
                );
                let art_top_inset = (NAVIGATION_INDICATOR_HEIGHT - size) * 0.5;
                box_view(Style::column().align(Align::Center)).children([
                    badge_headroom(art_top_inset),
                    box_view(indicator_style).children([anchor]),
                ])
            },
        )
    }

    fn navigation_bar_destination_with_artwork<M>(
        &self,
        id: &str,
        label: &str,
        name: &str,
        state: ChoiceState,
        message: M,
        build_indicator: impl FnOnce(Color, Style) -> View<M>,
    ) -> View<M> {
        let (icon_color, label_color) = navigation_inks(self, state);
        let mut indicator_style = navigation_indicator(self, 64., state.selected);
        indicator_style.max_width = Length::Percent(1.);
        let indicator = build_indicator(icon_color, indicator_style).without_interaction(None);
        let mut style = navigation_item_style(self, label_color, 80.).grow(1.);
        style.min_width = 48.;
        View::new(
            Node::new(Role::Button, name)
                .id(id)
                .selected(state.selected)
                .disabled(state.disabled)
                .current_page(state.selected)
                .text_scaling(TextScaling::Expand)
                .shrink_to_fit_width()
                .styled(style),
        )
        .children([
            indicator,
            nav_label(label, label_color).without_interaction(None),
        ])
        .on_press(message)
        .suppress_repeated_activation()
        .accessible_activation()
    }

    pub fn navigation_bar<M>(
        &self,
        id: &str,
        name: &str,
        items: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        View::new(
            Node::new(Role::Navigation, name).id(id).styled(
                Style::row()
                    .align(Align::Center)
                    .width(Length::Percent(1.))
                    .height(Length::Px(80.))
                    .background(self.colors.surface_container),
            ),
        )
        .children(items)
        .roving(Roving::horizontal(false))
    }

    /// Lay out bottom destinations in reading order for the given direction.
    /// Physical arrow keys follow the displayed direction.
    pub fn navigation_bar_with_direction<M>(
        &self,
        id: &str,
        name: &str,
        direction: LayoutDirection,
        items: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        let node = Node::new(Role::Navigation, name)
            .id(id)
            .text_scaling(TextScaling::Expand)
            .styled(
                Style::row()
                    .align(Align::Center)
                    .width(Length::Percent(1.))
                    .height(Length::Px(80.))
                    .background(self.colors.surface_container),
            );
        let node = match direction {
            LayoutDirection::LeftToRight => node,
            LayoutDirection::RightToLeft => node.reverse_row(),
        };
        View::new(node)
            .children(items)
            .roving(Roving::horizontal(false))
    }

    /// Build a baseline rail destination using host system colors.
    pub fn navigation_rail_item_with_system_colors<M>(
        &self,
        item: NavigationRailItem<'_, M>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.navigation_rail_vector_item(item, Some(colors), None)
    }

    /// Build a Baseline rail destination with retained selection motion.
    /// Advance the motion with the same destination ID used by the item.
    pub fn navigation_rail_item_with_motion<M>(
        &self,
        item: NavigationRailItem<'_, M>,
        colors: Option<SystemContrastColors>,
        motion: &NavigationBarMotion,
    ) -> View<M> {
        self.navigation_rail_vector_item(item, colors, Some(motion))
    }

    fn navigation_rail_vector_item<M>(
        &self,
        item: NavigationRailItem<'_, M>,
        colors: Option<SystemContrastColors>,
        motion: Option<&NavigationBarMotion>,
    ) -> View<M> {
        let state = item.state;
        let has_label = !item.label.trim().is_empty();
        let (icon_ink, label_ink) = if state.disabled {
            let Color(r, g, b, _) = self.colors.on_surface_variant;
            let ink = Color(r, g, b, 97);
            (ink, ink)
        } else {
            navigation_inks(self, state)
        };
        let (icon_ink, label_ink) = colors.map_or((icon_ink, label_ink), |c| {
            if state.disabled {
                let ink = c.disabled_text.unwrap_or(c.canvas.foreground);
                (ink, ink)
            } else if state.selected {
                (c.highlight.foreground, c.canvas.foreground)
            } else {
                (c.canvas.foreground, c.canvas.foreground)
            }
        });
        let layer_ink = colors.map_or(self.colors.on_surface, |c| {
            if state.selected {
                c.highlight.foreground
            } else {
                c.canvas.foreground
            }
        });
        let interaction_ink = (colors.is_none() && !state.selected && !state.disabled)
            .then_some(self.colors.on_surface);
        let mut indicator_style =
            navigation_indicator(self, 56., state.selected).state_layer(layer_ink);
        if let Some(c) = colors {
            indicator_style.background = if state.selected {
                c.highlight.background
            } else {
                Color::TRANSPARENT
            };
        }
        let rail_item_height = self
            .density
            .resolve(surface_material_tokens::components::nav_rail::ITEM_DENSITY_HEIGHT);
        if !has_label {
            indicator_style.height = Length::Px(rail_item_height);
        }
        let lane = motion.map(|m| {
            let fill = std::mem::replace(&mut indicator_style.background, Color::TRANSPARENT);
            // The host's HighlightText must always sit on Highlight.
            let progress = if colors.is_some() && state.selected {
                1.
            } else {
                m.progress_for(item.id, state.selected)
            };
            indicator_lane(item.id, fill, progress)
        });
        let indicator_id = format!("{}-indicator", item.id);
        let art =
            item.icon
                .view_with_interaction_ink(VectorIconSize::Dp24, icon_ink, interaction_ink);
        let indicator = View::new(
            Node::new(Role::Group, "")
                .id(&indicator_id)
                .styled(indicator_style)
                .keyboard_focus_only()
                .state_layer_alphas(20, 26, 26),
        )
        .children(lane.into_iter().chain([art]).chain(
            colors.filter(|_| state.disabled).map(|c| {
                crate::wide_navigation_rail::rail_disabled_cue(item.id, c.canvas.foreground)
            }),
        ))
        .without_interaction(None);
        let mut style = Style::column()
            .align(Align::Center)
            .justify(Align::Center)
            .gap(4.)
            .width(Length::Percent(1.))
            .padding(if has_label { 2. } else { 0. });
        style.min_height = rail_item_height;
        let node = Node::new(Role::Button, item.name())
            .id(item.id)
            .selected(state.selected)
            .disabled(state.disabled)
            .current_page(state.selected)
            .text_scaling(TextScaling::Expand)
            .focus_color(Color::TRANSPARENT)
            .styled(style);
        let node = if motion.is_some() {
            node.press_ripple_to_after(indicator_id, format!("{}-indicator-fill", item.id))
        } else {
            node.press_ripple_to(indicator_id)
        };
        let label = has_label.then(|| {
            let text_style = if state.selected {
                typography::LABEL_MEDIUM_EMPHASIZED
            } else {
                typography::LABEL_MEDIUM
            };
            let label = Node::new(Role::Text, "")
                .text(item.label)
                .text_alignment(TextAlignment::Center)
                .keyboard_focus_only()
                .styled(
                    Style::column()
                        .width(Length::Percent(1.))
                        .with_text_style(text_style)
                        .foreground(label_ink),
                );
            let label = if let Some(ink) = interaction_ink {
                label.foreground_on_parent_interaction(ink)
            } else {
                label
            };
            View::new(label).without_interaction(None)
        });
        let focus = crate::wide_navigation_rail::rail_focus_outline(
            colors.map_or(self.colors.secondary, |c| c.canvas.foreground),
            Style::default().absolute(Insets::all(0.)),
        );
        let view = View::new(node).children([indicator].into_iter().chain(label).chain([focus]));
        if state.disabled {
            view
        } else {
            view.on_press(item.message)
                .suppress_repeated_activation()
                .accessible_activation()
                .cursor(CursorStyle::Pointer)
        }
    }

    /// Build a baseline rail with host Canvas colors.
    pub fn navigation_rail_with_system_colors<M>(
        &self,
        id: &str,
        name: &str,
        items: impl IntoIterator<Item = View<M>>,
        colors: SystemContrastColors,
    ) -> View<M> {
        self.classic_navigation_rail(id, name, items, Some(colors))
    }

    fn classic_navigation_rail<M>(
        &self,
        id: &str,
        name: &str,
        items: impl IntoIterator<Item = View<M>>,
        colors: Option<SystemContrastColors>,
    ) -> View<M> {
        let style = Style::column()
            .align(Align::Stretch)
            .gap(4.)
            .width(Length::Px(80.))
            .background(colors.map_or(self.colors.surface, |c| c.canvas.background));
        let style = if let Some(c) = colors {
            style.border(1., c.canvas.foreground).clip(true)
        } else {
            style
        };
        // The zero-height spacers let the 4 dp gap give the vertical insets
        // without taking any width from the destinations.
        let edge = || box_view(Style::default().height(Length::Px(0.))).without_interaction(None);
        let rail = View::new(Node::new(Role::Navigation, name).id(id).styled(style))
            .children([edge()].into_iter().chain(items).chain([edge()]))
            .roving(Roving::vertical(false))
            .tab_through_roving_members();
        if colors.is_some() {
            rail.accessibility_scroll_pages().vertical_touch_scroll()
        } else {
            rail
        }
    }

    pub fn navigation_rail_item<M>(
        &self,
        id: &str,
        name: &str,
        icon: &str,
        state: ChoiceState,
        message: M,
    ) -> View<M> {
        let (icon_color, label_color) = navigation_inks(self, state);
        let indicator = View::new(
            Node::new(Role::Group, "")
                .id(format!("{id}-indicator"))
                .state_layer_alphas(20, 26, 26)
                .styled(
                    navigation_indicator(self, 56., state.selected)
                        .state_layer(self.colors.on_secondary_container),
                ),
        )
        .children([label(icon, icon_color, 24.)]);
        View::new(
            Node::new(Role::Button, name)
                .id(id)
                .state_layer_alphas(20, 26, 26)
                .selected(state.selected)
                .disabled(state.disabled)
                .styled(
                    navigation_item_style(self, label_color, 64.)
                        .width(Length::Percent(1.))
                        .padding(4.),
                )
                .press_ripple_to(format!("{id}-indicator")),
        )
        .children([indicator, nav_label(name, label_color)])
        .on_press(message)
        .suppress_repeated_activation()
    }

    /// Build a compact rail destination with a 24 dp vector icon.
    /// The icon and label are visual parts of one accessible button.
    pub fn navigation_rail_item_with_icon<M>(&self, item: NavigationRailItem<'_, M>) -> View<M> {
        self.navigation_rail_vector_item(item, None, None)
    }

    pub fn navigation_rail<M>(
        &self,
        id: &str,
        name: &str,
        items: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        self.classic_navigation_rail(id, name, items, None)
    }
    pub fn navigation_drawer_item<M>(
        &self,
        id: &str,
        name: &str,
        icon: &str,
        state: ChoiceState,
        message: M,
    ) -> View<M> {
        let color = if state.disabled {
            self.outline
        } else if state.selected {
            self.colors.on_secondary_container
        } else {
            self.colors.on_surface_variant
        };
        let item_height = self
            .density
            .resolve(surface_material_tokens::components::nav_drawer::ITEM_DENSITY_HEIGHT);
        let pad_y = ((item_height - 24.) * 0.5).max(4.);
        View::new(
            Node::new(Role::Button, name)
                .id(id)
                .state_layer_alphas(20, 26, 26)
                .selected(state.selected)
                .disabled(state.disabled)
                .styled(
                    Style::row()
                        .align(Align::Center)
                        .gap(12.)
                        .height(Length::Px(item_height))
                        .width(Length::Percent(1.))
                        .padding_edges(Edges {
                            top: pad_y,
                            right: 16.,
                            bottom: pad_y,
                            left: 16.,
                        })
                        .corners(shape::FULL)
                        .background(if state.selected {
                            self.colors.secondary_container
                        } else {
                            Color::TRANSPARENT
                        })
                        .foreground(self.primary)
                        .state_layer(color)
                        .transition(STATE_CHANGE),
                ),
        )
        .children([label(icon, color, 24.), label(name, color, 14.)])
        .on_press(message)
        .suppress_repeated_activation()
    }
    pub fn navigation_drawer<M>(
        &self,
        id: &str,
        name: &str,
        items: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        View::new(
            Node::new(Role::Navigation, name)
                .id(id)
                .styled(self.drawer_style()),
        )
        .children(items)
        .roving_first(Roving::vertical(false))
    }
    pub fn modal_navigation_drawer<M>(
        &self,
        id: &str,
        name: &str,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        let mut style = self
            .drawer_style()
            .background(self.colors.surface_container_low);
        style.height = Length::Percent(1.);
        style.max_width = Length::Percent(1.);
        let panel = View::new(
            Node::new(Role::Navigation, name)
                .id(id)
                .tab_index(-1)
                .styled(style)
                .box_shadows(self.elevation(Elevation::Level1)),
        )
        .children(items)
        .roving_first(Roving::vertical(false))
        .modal(dismiss);
        let mut layer = Style::row()
            .fixed(Insets::all(0.))
            .background(self.navigation_drawer_scrim());
        layer.z_index = 1000;
        View::new(
            Node::new(Role::Group, "Drawer overlay")
                .id(format!("{id}-layer"))
                .styled(layer),
        )
        .children([panel])
    }
    fn drawer_style(&self) -> Style {
        Style::column()
            .width(Length::Px(360.))
            .padding(12.)
            .gap(0.)
            .corners(shape::large_end(LayoutDirection::LeftToRight))
            .background(self.colors.surface)
    }
    pub fn chip<M>(
        &self,
        id: &str,
        text: &str,
        kind: ChipKind,
        state: ChoiceState,
        message: M,
        remove: Option<M>,
    ) -> View<M> {
        let mut children = vec![label(
            text,
            if state.selected {
                self.on_tonal
            } else {
                self.on_container
            },
            14.,
        )];
        if matches!(kind, ChipKind::Input) {
            if let Some(message) = remove {
                children.push(
                    View::new(
                        Node::new(Role::Button, format!("Remove {text}"))
                            .id(format!("{id}-remove"))
                            .text("×")
                            .styled(
                                Style::default()
                                    .width(Length::Px(24.))
                                    .height(Length::Px(24.))
                                    .foreground(self.on_container),
                            ),
                    )
                    .on_press(message)
                    .suppress_repeated_activation(),
                );
            }
        }
        View::new(
            Node::new(Role::Button, text)
                .id(id)
                .selected(state.selected)
                .disabled(state.disabled)
                .styled(
                    Style::row()
                        .padding(8.)
                        .gap(8.)
                        .align(Align::Center)
                        .corners(shape::SMALL)
                        .foreground(self.primary)
                        .border(1., self.outline)
                        .background(if state.selected {
                            self.tonal
                        } else {
                            Color::TRANSPARENT
                        })
                        .transition(STATE_CHANGE),
                ),
        )
        .children(children)
        .on_press(message)
        .suppress_repeated_activation()
    }
    pub fn slider<M>(
        &self,
        id: &str,
        name: &str,
        range: RangeValue,
        disabled: bool,
        handler: impl Fn(f64) -> M + 'static,
    ) -> View<M> {
        let fraction = if range.is_valid() {
            ((range.value - range.min) / (range.max - range.min)) as f32
        } else {
            0.
        };
        let color = if disabled { self.outline } else { self.primary };
        let track = box_view(
            Style::default()
                .width(Length::Percent(1.))
                .height(Length::Px(24.)),
        )
        .children([
            box_view(
                Style::default()
                    .height(Length::Px(4.))
                    .corners(shape::FULL)
                    .background(self.input_container)
                    .absolute(Insets {
                        left: Length::Px(0.),
                        right: Length::Px(0.),
                        top: Length::Px(10.),
                        ..Default::default()
                    }),
            ),
            box_view(
                Style::default()
                    .width(Length::Percent(fraction))
                    .height(Length::Px(4.))
                    .corners(shape::FULL)
                    .background(color)
                    .transition(STATE_CHANGE)
                    .absolute(offset(Length::Px(0.), Length::Px(10.))),
            ),
            box_view(
                Style::default()
                    .width(Length::Px(0.))
                    .height(Length::Px(24.))
                    .absolute(offset(Length::Percent(fraction), Length::Px(0.))),
            )
            .children([box_view(
                Style::default()
                    .width(Length::Px(20.))
                    .height(Length::Px(20.))
                    .corners(shape::FULL)
                    .background(color)
                    .transition(STATE_CHANGE)
                    .absolute(offset(Length::Px(-10.), Length::Px(2.))),
            )]),
        ]);
        View::new(
            Node::new(Role::Slider, name)
                .id(id)
                .range(range)
                .disabled(disabled)
                .styled(
                    Style::default()
                        .width(Length::Percent(1.))
                        .height(Length::Px(48.))
                        .padding(12.)
                        .foreground(color),
                ),
        )
        .children([track])
        .on_value(handler)
    }
    /// Linear progress: determinate when `value` is `Some`, otherwise an
    /// indeterminate bar whose position follows the application's `phase`.
    pub fn linear_progress<M>(
        &self,
        id: &str,
        name: &str,
        value: Option<f32>,
        phase: f32,
    ) -> View<M> {
        let clamp = |v: f32| if v.is_finite() { v.clamp(0., 1.) } else { 0. };
        let (range, bar) = match value {
            Some(v) => {
                let f = clamp(v);
                (
                    Some(RangeValue {
                        min: 0.,
                        max: 1.,
                        value: f as f64,
                        step: 0.01,
                    }),
                    Style::default()
                        .width(Length::Percent(f))
                        .height(Length::Px(4.))
                        .corners(shape::FULL)
                        .background(self.primary)
                        .absolute(offset(Length::Px(0.), Length::Px(0.))),
                )
            }
            None => {
                let p = clamp(phase);
                (
                    None,
                    Style::default()
                        .width(Length::Percent(0.4))
                        .height(Length::Px(4.))
                        .corners(shape::FULL)
                        .background(self.primary)
                        .absolute(offset(Length::Percent(p * 0.6), Length::Px(0.))),
                )
            }
        };
        let track = box_view(
            Style::default()
                .width(Length::Percent(1.))
                .height(Length::Px(4.)),
        )
        .children([
            box_view(
                Style::default()
                    .width(Length::Percent(1.))
                    .height(Length::Px(4.))
                    .corners(shape::FULL)
                    .background(self.colors.secondary_container)
                    .absolute(offset(Length::Px(0.), Length::Px(0.))),
            ),
            box_view(bar),
        ]);
        let mut node = Node::new(Role::Progress, name).id(id);
        if let Some(range) = range {
            node = node.range(range);
        }
        View::new(
            node.styled(
                Style::default()
                    .width(Length::Px(240.))
                    .height(Length::Px(4.)),
            ),
        )
        .children([track])
    }
    pub fn dialog<M>(
        &self,
        id: &str,
        title: &str,
        body: impl IntoIterator<Item = View<M>>,
        actions: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        let mut content = vec![View::new(
            Node::new(Role::Heading, title).text(title).styled(
                Style::default()
                    .with_text_style(typography::HEADLINE_SMALL)
                    .foreground(self.on_container),
            ),
        )];
        content.extend(body);
        content.push(
            View::new(
                Node::new(Role::Group, "Dialog actions")
                    .styled(Style::row().gap(8.).justify(Align::End).wrap(true)),
            )
            .children(actions),
        );
        let mut style = Style::column()
            .width(Length::Percent(1.))
            .padding(24.)
            .gap(16.)
            .corners(shape::EXTRA_LARGE)
            .background(self.container)
            .clip(true);
        style.max_width = Length::Px(560.);
        style.max_height = Length::Percent(1.);
        let panel = View::new(
            Node::new(Role::Dialog, title)
                .id(id)
                .tab_index(-1)
                .styled(style),
        )
        .children(content)
        .modal(dismiss);
        let mut layer = Style::default()
            .fixed(Insets::all(0.))
            .padding(24.)
            .align(Align::Center)
            .justify(Align::Center)
            .background(Color(0, 0, 0, 80));
        layer.z_index = 1000;
        View::new(
            Node::new(Role::Group, "Dialog overlay")
                .id(format!("{id}-layer"))
                .styled(layer),
        )
        .children([panel])
    }
    /// Basic dialog with an optional icon, a headline, optional supporting
    /// text, extra content and actions, using the M3 dialog tokens.
    #[allow(clippy::too_many_arguments)]
    pub fn dialog_with<M>(
        &self,
        id: &str,
        icon: Option<&str>,
        headline: &str,
        supporting: &str,
        extra: impl IntoIterator<Item = View<M>>,
        actions: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        let mut content = Vec::new();
        if let Some(glyph) = icon {
            content.push(
                View::new(
                    Node::new(Role::Group, "Dialog icon")
                        .id(format!("{id}-icon"))
                        .styled(Style::default().align(Align::Center)),
                )
                .children([label(glyph, self.colors.secondary, 24.)]),
            );
        }
        content.push(View::new(
            Node::new(Role::Heading, headline)
                .id(format!("{id}-headline"))
                .text(headline)
                .styled(
                    Style::default()
                        .with_text_style(typography::HEADLINE_SMALL)
                        .foreground(self.colors.on_surface),
                ),
        ));
        if !supporting.is_empty() {
            content.push(View::new(
                Node::new(Role::Text, supporting)
                    .id(format!("{id}-supporting"))
                    .text(supporting)
                    .styled(
                        Style::default()
                            .with_text_style(typography::BODY_MEDIUM)
                            .foreground(self.colors.on_surface_variant),
                    ),
            ));
        }
        content.extend(extra);
        content.push(
            View::new(
                Node::new(Role::Group, "Dialog actions")
                    .styled(Style::row().gap(8.).justify(Align::End).wrap(true)),
            )
            .children(actions),
        );
        let mut style = Style::column()
            .width(Length::Percent(1.))
            .padding(24.)
            .gap(16.)
            .corners(shape::EXTRA_LARGE)
            .background(self.colors.surface_container_high)
            .clip(true);
        style.max_width = Length::Px(560.);
        style.max_height = Length::Percent(1.);
        if icon.is_some() {
            style.align = Align::Center;
        }
        let panel = View::new(
            Node::new(Role::Dialog, headline)
                .id(id)
                .tab_index(-1)
                .styled(style),
        )
        .children(content)
        .modal(dismiss);
        let sc = self.colors.scrim;
        let mut layer = Style::default()
            .fixed(Insets::all(0.))
            .padding(24.)
            .align(Align::Center)
            .justify(Align::Center)
            .background(Color(sc.0, sc.1, sc.2, 82));
        layer.z_index = 1000;
        View::new(
            Node::new(Role::Group, "Dialog overlay")
                .id(format!("{id}-layer"))
                .styled(layer),
        )
        .children([panel])
    }
    pub fn bottom_sheet<M>(
        &self,
        id: &str,
        name: &str,
        content: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        self.sheet_panel(
            id,
            name,
            Role::Group,
            content,
            None,
            crate::bottom_sheet::MAX_WIDTH,
        )
    }
    pub fn modal_bottom_sheet<M>(
        &self,
        id: &str,
        name: &str,
        content: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        self.modal_bottom_sheet_for_width(
            id,
            name,
            crate::bottom_sheet::MAX_WIDTH,
            content,
            dismiss,
        )
    }

    /// Build a content-sized modal sheet within the supplied viewport width.
    pub fn modal_bottom_sheet_for_width<M>(
        &self,
        id: &str,
        name: &str,
        viewport_width: f32,
        content: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        let panel = self.sheet_panel(
            id,
            name,
            Role::Dialog,
            content,
            Some(dismiss),
            crate::bottom_sheet::max_width_for_layout(viewport_width),
        );
        let Color(r, g, b, _) = self.colors.scrim;
        let mut layer = Style::default()
            .fixed(Insets::all(0.))
            .align(Align::Center)
            .justify(Align::End)
            .background(Color(r, g, b, crate::bottom_sheet::SCRIM_ALPHA));
        layer.z_index = 1000;
        View::new(
            Node::new(Role::Group, "Sheet overlay")
                .id(format!("{id}-layer"))
                .styled(layer),
        )
        .children([panel])
    }
    fn sheet_panel<M>(
        &self,
        id: &str,
        name: &str,
        role: Role,
        content: impl IntoIterator<Item = View<M>>,
        dismiss: Option<M>,
        max_width: f32,
    ) -> View<M> {
        let mut style = Style::column()
            .align(Align::Center)
            .width(Length::Percent(1.))
            .padding(16.)
            .gap(16.)
            .corners(shape::EXTRA_LARGE_TOP)
            .background(self.colors.surface_container_low)
            .clip(true);
        style.max_width = Length::Px(max_width);
        let panel =
            View::new(Node::new(role, name).id(id).tab_index(-1).styled(style)).children(content);
        match dismiss {
            Some(dismiss) => panel.modal(dismiss),
            None => panel,
        }
    }
    pub fn menu_item<M>(&self, id: &str, text: &str, disabled: bool, message: M) -> View<M> {
        let item_height = self.density.scale_height(
            surface_material_tokens::components::menu::ITEM_HEIGHT,
            surface_material_tokens::components::menu::MIN_VISUAL_HEIGHT,
        );
        let pad = self.density.scale_padding(12., 8.);
        View::new(
            Node::new(Role::MenuItem, text)
                .id(id)
                .disabled(disabled)
                .styled(
                    Style::row()
                        .padding(pad)
                        .height(Length::Px(item_height))
                        .align(Align::Center)
                        .foreground(self.primary),
                ),
        )
        .children([label(
            text,
            if disabled {
                self.outline
            } else {
                self.on_container
            },
            14.,
        )])
        .on_press(message)
        .suppress_repeated_activation()
    }
    pub fn menu_item_with<M>(
        &self,
        id: &str,
        text: &str,
        leading: Option<&str>,
        trailing: Option<&str>,
        state: ChoiceState,
        message: M,
    ) -> View<M> {
        let text_color = if state.disabled {
            self.outline
        } else if state.selected {
            self.colors.on_secondary_container
        } else {
            self.on_container
        };
        let muted = if state.disabled {
            self.outline
        } else if state.selected {
            self.colors.on_secondary_container
        } else {
            self.colors.on_surface_variant
        };
        let mut children = Vec::new();
        if let Some(glyph) = leading {
            children.push(label(glyph, muted, 24.));
        }
        children.push(label(text, text_color, 14.));
        if let Some(shortcut) = trailing {
            children.push(box_view(Style::default().grow(1.)));
            children.push(label(shortcut, muted, 14.));
        }
        let item_height = self.density.scale_height(
            surface_material_tokens::components::menu::ITEM_HEIGHT,
            surface_material_tokens::components::menu::MIN_VISUAL_HEIGHT,
        );
        let pad = self.density.scale_padding(12., 8.);
        View::new(
            Node::new(Role::MenuItem, text)
                .id(id)
                .selected(state.selected)
                .disabled(state.disabled)
                .styled(
                    Style::row()
                        .align(Align::Center)
                        .gap(12.)
                        .padding(pad)
                        .height(Length::Px(item_height))
                        .width(Length::Percent(1.))
                        .background(if state.selected {
                            self.colors.secondary_container
                        } else {
                            Color::TRANSPARENT
                        })
                        .foreground(self.primary)
                        .state_layer(text_color)
                        .transition(STATE_CHANGE),
                ),
        )
        .children(children)
        .on_press(message)
        .suppress_repeated_activation()
    }
    pub fn menu_at<M>(
        &self,
        id: &str,
        name: &str,
        position: (f32, f32),
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        self.menu_at_with_options(
            crate::MenuAtOptions::new(id, name, position),
            items,
            dismiss,
        )
    }

    /// Build a point-anchored context menu with viewport collision flipping
    /// (`Below ↔ Above`, `Trailing ↔ Leading` within the 8 dp safe inset),
    /// density scaling, vertical scroll clamping, and focus restoration.
    ///
    /// `options.viewport` set to `None` uses the runtime viewport
    /// ([`surface_app::view_viewport`]), so [`Self::menu_at`] flips too.
    /// Item views with a `MenuItem` root and a stable ID get the 500 ms
    /// typeahead; the buffer is kept per menu ID. Use
    /// [`Self::menu_at_with_typeahead_state`] to own the buffer.
    pub fn menu_at_with_options<M>(
        &self,
        options: crate::MenuAtOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        dismiss: M,
    ) -> View<M> {
        self.menu_at_impl(options, items, None, dismiss)
    }

    /// [`Self::menu_at_with_options`] with a caller-owned typeahead buffer.
    pub fn menu_at_with_typeahead_state<M>(
        &self,
        options: crate::MenuAtOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        state: &crate::SharedMenuTypeahead,
        dismiss: M,
    ) -> View<M> {
        self.menu_at_impl(options, items, Some(state), dismiss)
    }

    fn menu_at_impl<M>(
        &self,
        options: crate::MenuAtOptions<'_>,
        items: impl IntoIterator<Item = View<M>>,
        state: Option<&crate::SharedMenuTypeahead>,
        dismiss: M,
    ) -> View<M> {
        let themed = self.with_density_override(options.density);
        let items: Vec<_> = items.into_iter().collect();
        let padding = themed.menu_outer_padding();
        let item_height = themed.menu_item_height();
        // Item views made elsewhere keep their own fixed or minimum height.
        let rows_height: f32 = items
            .iter()
            .map(|item| {
                let style = item.node().style();
                match style.height {
                    Length::Px(height) if height.is_finite() && height > 0. => height,
                    _ => style.min_height.max(item_height),
                }
            })
            .sum();
        let desired_height = (2. * padding + rows_height).max(item_height);
        let bounds = crate::command_menu::resolve_menu_at_bounds(&options, desired_height);
        let typeahead_items: std::rc::Rc<Vec<crate::command_menu::OwnedTypeaheadItem>> =
            std::rc::Rc::new(
                items
                    .iter()
                    .filter(|item| item.node().role() == Role::MenuItem)
                    .filter_map(|item| {
                        let node = item.node();
                        Some(crate::command_menu::OwnedTypeaheadItem {
                            id: node.stable_id()?.to_owned(),
                            label: node.name().to_owned(),
                            disabled: node.is_disabled(),
                        })
                    })
                    .collect(),
            );
        let items: Vec<View<M>> = if typeahead_items.is_empty() {
            items
        } else {
            let state = crate::command_menu::typeahead_state_for(options.id, state);
            items
                .into_iter()
                .map(|item| {
                    let id = (item.node().role() == Role::MenuItem)
                        .then(|| item.node().stable_id().map(str::to_owned))
                        .flatten();
                    match id {
                        Some(id) => {
                            item.on_key_focus(crate::command_menu::make_item_focus_handler(
                                std::rc::Rc::clone(&state),
                                std::rc::Rc::clone(&typeahead_items),
                                id,
                            ))
                        }
                        None => item,
                    }
                })
                .collect()
        };
        let mut style = Style::column()
            .width(Length::Px(bounds.width))
            .padding(padding)
            .corners(shape::EXTRA_SMALL)
            .background(self.colors.surface_container_high)
            .clip(true)
            .fixed(offset(Length::Px(bounds.x), Length::Px(bounds.y)));
        if crate::command_menu::menu_at_viewport(&options).is_some() {
            style = style.height(Length::Px(bounds.height));
        }
        style.z_index = 1001;
        let mut view = View::new(
            Node::new(Role::Menu, options.name)
                .id(options.id)
                .tab_index(-1)
                .styled(style)
                .box_shadows(self.elevation(Elevation::Level2)),
        )
        .children(items)
        .roving(Roving::vertical(false))
        .menu_keyboard_navigation()
        .vertical_touch_scroll()
        .accessibility_scroll_pages()
        .modal(dismiss)
        .dismiss_modal_on_tab();
        if let Some(target) = options.restore_focus_to {
            view = view.modal_focus_fallback(target);
        }
        view
    }
    pub fn divider<M>(&self, id: &str) -> View<M> {
        View::new(
            Node::new(Role::Separator, "Divider").id(id).styled(
                Style::default()
                    .height(Length::Px(1.))
                    .background(self.colors.outline_variant),
            ),
        )
    }
    pub fn divider_with<M>(&self, id: &str, kind: DividerKind) -> View<M> {
        match kind {
            DividerKind::Full => self.divider(id),
            DividerKind::Inset | DividerKind::MiddleInset => {
                let spacer = || {
                    View::new(
                        Node::new(Role::Group, "Divider spacer")
                            .styled(Style::default().width(Length::Px(16.))),
                    )
                };
                let line = View::new(
                    Node::new(Role::Separator, "Divider").id(id).styled(
                        Style::default()
                            .height(Length::Px(1.))
                            .grow(1.)
                            .background(self.colors.outline_variant),
                    ),
                );
                let mut items = vec![spacer(), line];
                if kind == DividerKind::MiddleInset {
                    items.push(spacer());
                }
                View::new(
                    Node::new(Role::Group, "Divider inset")
                        .id(format!("{id}-inset"))
                        .styled(Style::row().width(Length::Percent(1.))),
                )
                .children(items)
            }
        }
    }
    pub fn vertical_divider<M>(&self, id: &str) -> View<M> {
        View::new(
            Node::new(Role::Separator, "Vertical divider")
                .id(id)
                .styled(
                    Style::default()
                        .width(Length::Px(1.))
                        .height(Length::Percent(1.))
                        .background(self.colors.outline_variant),
                ),
        )
    }
    pub fn search_bar<M>(
        &self,
        id: &str,
        name: &str,
        query: &str,
        leading: &str,
        on_input: impl Fn(String) -> M + 'static,
        clear: M,
    ) -> View<M> {
        let input = View::new(
            Node::new(Role::TextInput, name)
                .id(format!("{id}-input"))
                .text(query)
                .styled(
                    Style::default()
                        .with_text_style(typography::BODY_LARGE)
                        .grow(1.)
                        .foreground(self.colors.on_surface),
                ),
        )
        .on_input(on_input)
        .cursor(CursorStyle::Text);
        let mut children = vec![label(leading, self.colors.on_surface_variant, 24.), input];
        if !query.is_empty() {
            children.push(
                View::new(
                    Node::new(Role::Button, "Clear")
                        .id(format!("{id}-clear"))
                        .state_layer_alphas(20, 26, 26)
                        .styled(
                            Style::row()
                                .align(Align::Center)
                                .justify(Align::Center)
                                .width(Length::Px(40.))
                                .height(Length::Px(40.))
                                .corners(shape::FULL)
                                .foreground(self.primary)
                                .state_layer(self.colors.on_surface_variant)
                                .transition(STATE_CHANGE),
                        ),
                )
                .children([label("×", self.colors.on_surface_variant, 24.)])
                .on_press(clear)
                .suppress_repeated_activation(),
            );
        }
        let bar_height = self.density.scale_height(
            surface_material_tokens::components::search::BAR_HEIGHT,
            surface_material_tokens::components::search::MIN_VISUAL_HEIGHT,
        );
        View::new(
            Node::new(Role::Group, name).id(id).styled(
                Style::row()
                    .align(Align::Center)
                    .gap(16.)
                    .padding(self.density.scale_padding(16., 10.))
                    .height(Length::Px(bar_height))
                    .width(Length::Percent(1.))
                    .corners(shape::FULL)
                    .background(self.colors.surface_container_high),
            ),
        )
        .children(children)
    }
    pub fn outlined_card<M>(
        &self,
        id: &str,
        children: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        View::new(
            Node::new(Role::Group, "Card").id(id).styled(
                Style::column()
                    .padding(24.)
                    .gap(16.)
                    .corners(shape::MEDIUM)
                    .background(self.background)
                    .border(1., self.outline),
            ),
        )
        .children(children)
    }
    /// A card with one of the three M3 container kinds. `name` is the accessible name.
    pub fn card_with<M>(
        &self,
        id: &str,
        name: &str,
        kind: CardKind,
        children: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        View::new(
            Node::new(Role::Group, name)
                .id(id)
                .styled(self.card_style(kind, false)),
        )
        .children(children)
    }
    /// A pressable card. It is a button with focus, press and disabled states.
    #[allow(clippy::too_many_arguments)]
    pub fn action_card<M>(
        &self,
        id: &str,
        name: &str,
        kind: CardKind,
        disabled: bool,
        message: M,
        children: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        View::new(
            Node::new(Role::Button, name)
                .id(id)
                .disabled(disabled)
                .styled(self.card_style(kind, disabled)),
        )
        .children(children)
        .on_press(message)
        .suppress_repeated_activation()
        .accessible_activation()
    }
    fn card_style(&self, kind: CardKind, disabled: bool) -> Style {
        let padding = self.density.scale_padding(
            surface_material_tokens::components::card::CONTENT_PADDING,
            surface_material_tokens::components::card::MIN_CONTENT_PADDING,
        );
        let gap = self.density.scale_padding(
            surface_material_tokens::components::card::CONTENT_GAP,
            surface_material_tokens::components::card::MIN_CONTENT_GAP,
        );
        let style = Style::column()
            .padding(padding)
            .gap(gap)
            .corners(shape::MEDIUM)
            .foreground(self.colors.on_surface)
            .state_layer(self.colors.on_surface);
        let style = match kind {
            CardKind::Elevated => style.background(self.colors.surface_container_low),
            CardKind::Filled => style.background(self.colors.surface_container_highest),
            CardKind::Outlined => style
                .background(self.colors.surface)
                .border(1., self.colors.outline_variant),
        };
        if disabled {
            style.background(self.disabled).foreground(self.outline)
        } else {
            style
        }
    }
    /// A transient interaction layer over an opaque component surface.
    pub fn state_layer(
        &self,
        surface: Color,
        foreground: Color,
        pressed: bool,
        hovered: bool,
    ) -> Color {
        blend(
            surface,
            foreground,
            if pressed {
                0.12
            } else if hovered {
                0.08
            } else {
                0.
            },
        )
    }
}
