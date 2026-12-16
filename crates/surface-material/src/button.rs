use surface::{
    Color, Corners, Length, MeasuredGroupLayout, Node, Rect, Role, Style, TextAlignment,
    TextMeasurer, TextScaling, TextStyle,
};
use surface_app::{CursorStyle, DisplayContrast, View};

use crate::{
    motion::MotionSpeed, shape::LayoutDirection, typography, Density, Elevation, Theme, VectorIcon,
};
use surface_material_tokens::components::button as tok;

pub(crate) const MIN_TARGET: f32 = 48.;
pub(crate) const DENSE_TARGET: f32 = 32.;
pub(crate) const FOCUS_WIDTH: f32 = 3.;
pub(crate) const FOCUS_OUTSET: f32 = 2. + FOCUS_WIDTH;
pub(crate) const HOVER: u8 = 20;
pub(crate) const ACTIVE: u8 = 26;

/// Minimum layout target size for Material buttons and icon buttons.
///
/// [`Self::Touch`] (48 dp) is the default and must be kept for touch apps.
/// [`Self::Desktop`] (32 dp) is strictly for pointer devices in dense desktop toolbars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonTargetDensity {
    /// Default 48 dp minimum target footprint for touch and general use.
    #[default]
    Touch,
    /// Opt-in 32 dp minimum target footprint for pointer devices in dense desktop toolbars.
    ///
    /// Touch apps must keep [`Self::Touch`] (48 dp).
    Desktop,
}

impl ButtonTargetDensity {
    pub(crate) const fn min_target(self) -> f32 {
        match self {
            Self::Touch => MIN_TARGET,
            Self::Desktop => DENSE_TARGET,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonAppearance {
    Elevated,
    #[default]
    Filled,
    Tonal,
    Outlined,
    Text,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    ExtraSmall,
    #[default]
    Small,
    Medium,
    Large,
    ExtraLarge,
}

/// The shape of a command or an off toggle. An on toggle uses the other shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonShape {
    #[default]
    Round,
    Square,
}

/// A decorative icon at the logical start or end of the text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ButtonIcon<'a> {
    Leading(&'a VectorIcon),
    Trailing(&'a VectorIcon),
}

#[derive(Clone, Copy, Debug)]
pub struct ButtonOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    /// A stable localized name. A blank name uses the visible label.
    pub accessible_name: Option<&'a str>,
    pub appearance: ButtonAppearance,
    pub size: ButtonSize,
    pub shape: ButtonShape,
    pub direction: LayoutDirection,
    pub disabled: bool,
    /// The current application-owned toggle state. Text buttons are commands.
    pub checked: Option<bool>,
    pub icon: Option<ButtonIcon<'a>>,
    /// Available width in dp. Reserve space around it for the focus outline.
    pub max_width: f32,
    /// Current text scale. The button measures and paints with the same scale.
    pub text_scale: f32,
}

impl<'a> ButtonOptions<'a> {
    pub fn new(id: &'a str, label: &'a str, max_width: f32) -> Self {
        Self {
            id,
            label,
            accessible_name: None,
            appearance: ButtonAppearance::Filled,
            size: ButtonSize::Small,
            shape: ButtonShape::Round,
            direction: LayoutDirection::LeftToRight,
            disabled: false,
            checked: None,
            icon: None,
            max_width,
            text_scale: 1.,
        }
    }
}

/// A Baseline Material command with an optional decorative vector icon.
#[derive(Clone, Copy, Debug)]
pub struct BaselineButtonOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub appearance: ButtonAppearance,
    pub direction: LayoutDirection,
    pub disabled: bool,
    pub icon: Option<ButtonIcon<'a>>,
    pub max_width: f32,
    pub text_scale: f32,
}

impl<'a> BaselineButtonOptions<'a> {
    pub fn new(id: &'a str, label: &'a str, max_width: f32) -> Self {
        Self {
            id,
            label,
            accessible_name: None,
            appearance: ButtonAppearance::Filled,
            direction: LayoutDirection::LeftToRight,
            disabled: false,
            icon: None,
            max_width,
            text_scale: 1.,
        }
    }
}

impl Theme {
    /// Build a Material 3 button with one named action and optional vector art.
    ///
    /// Each activation emits the supplied message once. Apply a toggle's next
    /// state in the application. A text appearance supports commands only.
    /// Use a unique stable ID and leave 5 dp around the face for focus.
    /// Returns `None` for blank content or an invalid width, scale or mode.
    pub fn button_with_options<M>(
        &self,
        options: ButtonOptions<'_>,
        message: M,
    ) -> Option<View<M>> {
        self.build_button(options, message, DisplayContrast::Normal, false, None)
    }

    /// Build a Material 3 button with an explicit target density.
    ///
    /// Use [`ButtonTargetDensity::Desktop`] only for pointer devices in dense desktop
    /// toolbars; touch apps must keep [`ButtonTargetDensity::Touch`] (48 dp).
    pub fn button_with_target_density<M>(
        &self,
        options: ButtonOptions<'_>,
        density: ButtonTargetDensity,
        message: M,
    ) -> Option<View<M>> {
        self.build_button(
            options,
            message,
            DisplayContrast::Normal,
            false,
            Some(density),
        )
    }

    /// Build an Expressive button using caller-selected host contrast colors.
    pub fn button_with_display_contrast<M>(
        &self,
        options: ButtonOptions<'_>,
        message: M,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        self.build_button(options, message, contrast, false, None)
    }

    /// Build an Expressive button using caller-selected host contrast colors and target density.
    ///
    /// Use [`ButtonTargetDensity::Desktop`] only for pointer devices in dense desktop
    /// toolbars; touch apps must keep [`ButtonTargetDensity::Touch`] (48 dp).
    pub fn button_with_display_contrast_and_target_density<M>(
        &self,
        options: ButtonOptions<'_>,
        contrast: DisplayContrast,
        density: ButtonTargetDensity,
        message: M,
    ) -> Option<View<M>> {
        self.build_button(options, message, contrast, false, Some(density))
    }

    /// Build a Baseline command using caller-selected host contrast colors.
    pub fn baseline_button_with_display_contrast<M>(
        &self,
        options: BaselineButtonOptions<'_>,
        message: M,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        self.build_baseline_button(options, contrast, None, message)
    }

    /// Build a Baseline command using caller-selected host contrast colors and target density.
    ///
    /// Use [`ButtonTargetDensity::Desktop`] only for pointer devices in dense desktop
    /// toolbars; touch apps must keep [`ButtonTargetDensity::Touch`] (48 dp).
    pub fn baseline_button_with_display_contrast_and_target_density<M>(
        &self,
        options: BaselineButtonOptions<'_>,
        contrast: DisplayContrast,
        density: ButtonTargetDensity,
        message: M,
    ) -> Option<View<M>> {
        self.build_baseline_button(options, contrast, Some(density), message)
    }

    fn build_baseline_button<M>(
        &self,
        options: BaselineButtonOptions<'_>,
        contrast: DisplayContrast,
        target_density: Option<ButtonTargetDensity>,
        message: M,
    ) -> Option<View<M>> {
        let options = ButtonOptions {
            id: options.id,
            label: options.label,
            accessible_name: options.accessible_name,
            appearance: options.appearance,
            size: ButtonSize::Small,
            shape: ButtonShape::Round,
            direction: options.direction,
            disabled: options.disabled,
            checked: None,
            icon: options.icon,
            max_width: options.max_width,
            text_scale: options.text_scale,
        };
        self.build_button(options, message, contrast, true, target_density)
    }

    fn build_button<M>(
        &self,
        options: ButtonOptions<'_>,
        message: M,
        contrast: DisplayContrast,
        baseline: bool,
        target_density: Option<ButtonTargetDensity>,
    ) -> Option<View<M>> {
        let mut tokens = options.size.tokens_for_density(self.density);
        let min_target = match target_density {
            Some(density) => density.min_target(),
            None => self.hit_target_size(tokens.height.min(MIN_TARGET), self.density),
        };
        if options.id.trim().is_empty()
            || options.label.trim().is_empty()
            || !options.max_width.is_finite()
            || options.max_width < min_target
            || !options.text_scale.is_finite()
            || options.text_scale <= 0.
            || (options.appearance == ButtonAppearance::Text && options.checked.is_some())
        {
            return None;
        }
        let (icon_padding, label_padding) = if baseline {
            tokens.icon = 18.;
            match (options.appearance, options.icon.is_some()) {
                (ButtonAppearance::Text, true) => (12., 16.),
                (ButtonAppearance::Text, false) => (12., 12.),
                (_, true) => (16., 24.),
                (_, false) => (24., 24.),
            }
        } else {
            (tokens.side, tokens.side)
        };
        let font = tokens.font.clone().scaled(options.text_scale);
        if !font.font_size.is_finite() || !font.line_height.is_some_and(f32::is_finite) {
            return None;
        }
        let layout = Layout {
            label: options.label.into(),
            tokens: tokens.clone(),
            font: font.clone(),
            icon_side: options.icon.map(IconSide::from),
            icon_padding,
            label_padding,
            direction: options.direction,
            max_width: options.max_width,
        };
        let palette = Palette::new(self, options, contrast, baseline);
        let name = options
            .accessible_name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(options.label);
        let face_id = format!("{}-face", options.id);
        let mut action_style = Style::column();
        action_style.min_width = min_target;
        action_style.min_height = min_target;
        action_style.max_width = Length::Px(options.max_width);
        let focused_border = baseline
            && !options.disabled
            && options.appearance == ButtonAppearance::Outlined
            && !matches!(contrast, DisplayContrast::Forced(_));
        let mut action = Node::new(Role::Button, name)
            .id(options.id)
            .styled(action_style)
            .focus_color(Color::TRANSPARENT)
            .disabled(options.disabled)
            .measured_group(ButtonLayout(layout.clone(), focused_border, min_target));
        action = action.press_ripple_to(&face_id);
        if let Some(checked) = options.checked {
            action = action.checked(checked);
        }
        let label = View::new(
            Node::new(Role::Text, "")
                .id(format!("{}-label", options.id))
                .text(options.label)
                .text_scaling(TextScaling::Fixed)
                .text_alignment(TextAlignment::Center)
                .styled(
                    Style::column()
                        .foreground(palette.ink)
                        .with_text_style(font),
                ),
        );
        let icon = match options.icon {
            Some(ButtonIcon::Leading(art) | ButtonIcon::Trailing(art)) => Some(View::new(
                Node::new(Role::Group, "")
                    .id(format!("{}-icon", options.id))
                    .fill_contour(art.contour_dp(tokens.icon, palette.ink)?),
            )),
            None => None,
        };
        let round = (options.shape == ButtonShape::Round) != (options.checked == Some(true));
        let corners = |outset| {
            if round {
                Corners::full()
            } else {
                Corners::all(tokens.square + outset)
            }
        };
        let press = |outset| {
            (!options.disabled && !baseline).then_some(Corners::all(tokens.pressed + outset))
        };
        let mut face_node = Node::new(Role::Group, "")
            .id(&face_id)
            .styled(
                Style::column()
                    .corners(corners(0.))
                    .background(palette.fill)
                    .border(
                        palette.outline.map_or(0., |_| tokens.outline),
                        palette.outline.unwrap_or(Color::TRANSPARENT),
                    )
                    .state_layer(palette.state_ink),
            )
            .state_layer_alphas(HOVER, ACTIVE, ACTIVE)
            .box_shadows(self.elevation(palette.elevation))
            .interaction_box_shadows(Some(self.elevation(palette.hover_elevation)), None, None)
            .interaction_box_shadows_from_parent();
        let corner_spring = self.spatial_spring(MotionSpeed::Fast);
        if !baseline {
            face_node = face_node
                .interaction_corners(None, press(0.), None)
                .interaction_corners_from_parent()
                .animate_interaction_corners_with_spring(
                    corner_spring.stiffness(),
                    corner_spring.damping_ratio(),
                );
        }
        let face = View::new(face_node.measured_group(layout))
            .children(std::iter::once(label).chain(icon))
            .without_interaction(None);
        let mut focus_node = Node::new(Role::Group, "")
            .id(format!("{}-focus", options.id))
            .styled(Style::column().corners(corners(FOCUS_OUTSET)))
            .focus_color(match contrast {
                DisplayContrast::Forced(colors) => colors.canvas.foreground,
                _ => self.colors.secondary,
            })
            .focus_outline_width(FOCUS_WIDTH)
            .focus_outline_from_parent();
        if !baseline {
            focus_node = focus_node
                .interaction_corners(None, press(FOCUS_OUTSET), None)
                .interaction_corners_from_parent()
                .animate_interaction_corners_with_spring(
                    corner_spring.stiffness(),
                    corner_spring.damping_ratio(),
                );
        }
        let focus = View::new(focus_node).without_interaction(None);
        let focused_border = focused_border.then(|| {
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("{}-focused-border", options.id))
                    .styled(Style::column().corners(Corners::full()))
                    .focus_color(self.colors.primary)
                    .focus_outline_width(1.)
                    .focus_outline_from_parent(),
            )
            .without_interaction(None)
        });
        let button = View::new(action).children([face, focus].into_iter().chain(focused_border));
        if options.disabled {
            return Some(button);
        }
        Some(
            button
                .on_press(message)
                .accessible_activation()
                .accessibility_scroll_into_view()
                .focus_on_pointer_release()
                .protect_composition_on_press()
                .suppress_repeated_activation()
                .cursor(CursorStyle::Pointer),
        )
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Tokens {
    pub(crate) height: f32,
    pub(crate) side: f32,
    pub(crate) icon: f32,
    pub(crate) gap: f32,
    pub(crate) square: f32,
    pub(crate) pressed: f32,
    pub(crate) outline: f32,
    pub(crate) font: TextStyle,
}

impl ButtonSize {
    #[cfg(test)]
    pub(crate) fn tokens(self) -> Tokens {
        self.tokens_for_density(Density::Standard)
    }

    pub(crate) fn tokens_for_density(self, density: Density) -> Tokens {
        // Google M3 Button Size 399c, DSDB 41.1.12. The glyph gap of
        // a standalone extra-small button is 4 dp.
        let (base_height, min_height, side, icon, gap, square, pressed, outline, font) = match self
        {
            Self::ExtraSmall => (
                32.,
                tok::XS_MIN_VISUAL_HEIGHT,
                12.,
                20.,
                4.,
                12.,
                8.,
                1.,
                typography::LABEL_LARGE,
            ),
            Self::Small => (
                40.,
                tok::SM_MIN_VISUAL_HEIGHT,
                16.,
                20.,
                8.,
                12.,
                8.,
                1.,
                typography::LABEL_LARGE,
            ),
            Self::Medium => (
                56.,
                tok::MD_MIN_VISUAL_HEIGHT,
                24.,
                24.,
                8.,
                16.,
                12.,
                1.,
                typography::TITLE_MEDIUM,
            ),
            Self::Large => (
                96.,
                tok::LG_MIN_VISUAL_HEIGHT,
                48.,
                32.,
                12.,
                28.,
                16.,
                2.,
                typography::HEADLINE_SMALL,
            ),
            Self::ExtraLarge => (
                136.,
                tok::XL_MIN_VISUAL_HEIGHT,
                64.,
                40.,
                16.,
                28.,
                16.,
                3.,
                typography::HEADLINE_LARGE,
            ),
        };
        Tokens {
            height: density.scale_height(base_height, min_height),
            side,
            icon,
            gap,
            square,
            pressed,
            outline,
            font,
        }
    }
}

struct Palette {
    fill: Color,
    ink: Color,
    outline: Option<Color>,
    state_ink: Color,
    elevation: Elevation,
    hover_elevation: Elevation,
}

impl Palette {
    fn new(
        theme: &Theme,
        options: ButtonOptions<'_>,
        contrast: DisplayContrast,
        baseline: bool,
    ) -> Self {
        use ButtonAppearance::{Elevated, Filled, Outlined, Text, Tonal};
        let c = theme.colors;
        if let DisplayContrast::Forced(colors) = contrast {
            let (fill, ink) = if options.disabled {
                (
                    colors.canvas.background,
                    colors.disabled_text.unwrap_or(colors.canvas.foreground),
                )
            } else if options.checked == Some(true) {
                (colors.highlight.background, colors.highlight.foreground)
            } else if options.appearance == Text {
                (colors.canvas.background, colors.canvas.foreground)
            } else {
                (colors.button.background, colors.button.foreground)
            };
            return Self {
                fill,
                ink,
                outline: (options.appearance != Text).then_some(ink),
                state_ink: if options.disabled {
                    Color::TRANSPARENT
                } else {
                    ink
                },
                elevation: Elevation::Level0,
                hover_elevation: Elevation::Level0,
            };
        }
        if baseline {
            let transparent = Color::TRANSPARENT;
            let alpha = |Color(r, g, b, _): Color, a| Color(r, g, b, a);
            if options.disabled {
                return Self {
                    fill: if matches!(options.appearance, Outlined | Text) {
                        transparent
                    } else {
                        alpha(c.on_surface, 31)
                    },
                    ink: alpha(c.on_surface, 97),
                    outline: (options.appearance == Outlined).then_some(alpha(c.on_surface, 31)),
                    state_ink: transparent,
                    elevation: Elevation::Level0,
                    hover_elevation: Elevation::Level0,
                };
            }
            let (fill, ink, outline) = match options.appearance {
                Elevated => (c.surface_container_low, c.primary, None),
                Filled => (c.primary, c.on_primary, None),
                Tonal => (c.secondary_container, c.on_secondary_container, None),
                Outlined => (transparent, c.primary, Some(c.outline)),
                Text => (transparent, c.primary, None),
            };
            let (elevation, hover_elevation) = match options.appearance {
                Elevated => (Elevation::Level1, Elevation::Level2),
                Filled | Tonal => (Elevation::Level0, Elevation::Level1),
                Outlined | Text => (Elevation::Level0, Elevation::Level0),
            };
            return Self {
                fill,
                ink,
                outline,
                state_ink: ink,
                elevation,
                hover_elevation,
            };
        }
        let outline = (options.appearance == Outlined && options.checked != Some(true))
            .then_some(c.outline_variant);
        if options.disabled {
            let Color(r, g, b, _) = c.on_surface;
            return Self {
                fill: Color(r, g, b, 26),
                ink: Color(r, g, b, 97),
                outline,
                state_ink: Color::TRANSPARENT,
                elevation: Elevation::Level0,
                hover_elevation: Elevation::Level0,
            };
        }
        let (fill, ink) = match (options.appearance, options.checked) {
            (Elevated, Some(true)) | (Filled, None | Some(true)) => (c.primary, c.on_primary),
            (Elevated, _) => (c.surface_container_low, c.primary),
            (Filled, Some(false)) => (c.surface_container, c.on_surface_variant),
            (Tonal, Some(true)) => (c.secondary, c.on_secondary),
            (Tonal, _) => (c.secondary_container, c.on_secondary_container),
            (Outlined, Some(true)) => (c.inverse_surface, c.inverse_on_surface),
            (Outlined, _) => (Color::TRANSPARENT, c.on_surface_variant),
            (Text, _) => (Color::TRANSPARENT, c.primary),
        };
        let (elevation, hover_elevation) = match options.appearance {
            Elevated => (Elevation::Level1, Elevation::Level2),
            Filled | Tonal => (Elevation::Level0, Elevation::Level1),
            Outlined | Text => (Elevation::Level0, Elevation::Level0),
        };
        Self {
            fill,
            ink,
            outline,
            state_ink: ink,
            elevation,
            hover_elevation,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum IconSide {
    Leading,
    Trailing,
}

impl From<ButtonIcon<'_>> for IconSide {
    fn from(icon: ButtonIcon<'_>) -> Self {
        match icon {
            ButtonIcon::Leading(_) => Self::Leading,
            ButtonIcon::Trailing(_) => Self::Trailing,
        }
    }
}

#[derive(Clone, Debug)]
struct Layout {
    label: String,
    tokens: Tokens,
    font: TextStyle,
    icon_side: Option<IconSide>,
    icon_padding: f32,
    label_padding: f32,
    direction: LayoutDirection,
    max_width: f32,
}

struct Content {
    width: f32,
    height: f32,
    label_width: f32,
    label_height: f32,
    icon: f32,
    extra: f32,
    vertical: bool,
}

impl Layout {
    fn content(&self, available: f32, fonts: &mut dyn TextMeasurer) -> Content {
        let natural = fonts.measure_text(&self.label, &self.font, None).0.max(1.);
        let minimum_label = natural.min(self.font.font_size.max(1.));
        let icon = self.icon_side.map_or(0., |_| self.tokens.icon);
        let gap = if icon > 0. { self.tokens.gap } else { 0. };
        let extra = icon + gap;
        let padding = self.icon_padding + self.label_padding;
        let width = (natural + extra + padding).ceil().min(available);
        let vertical = icon > 0. && width < extra + minimum_label;
        let usable = if vertical { width } else { width - extra };
        let available_padding = (usable - natural.min(2. * minimum_label)).clamp(0., padding);
        let label_width = natural.min((usable - available_padding).max(1.));
        let label_height = fonts
            .measure_text(&self.label, &self.font, Some(label_width))
            .1
            .ceil();
        let content_height = if vertical {
            label_height + extra
        } else {
            label_height.max(icon)
        };
        let rule_inset = ((self.tokens.height
            - self
                .tokens
                .font
                .line_height
                .unwrap_or(self.tokens.font.font_size)
                .max(icon))
            / 2.)
            .max(4.);
        Content {
            width,
            height: self.tokens.height.max(content_height + 2. * rule_inset),
            label_width,
            label_height,
            icon,
            extra,
            vertical,
        }
    }

    fn art_left(&self) -> bool {
        matches!(
            (self.icon_side, self.direction),
            (Some(IconSide::Leading), LayoutDirection::LeftToRight)
                | (Some(IconSide::Trailing), LayoutDirection::RightToLeft)
        )
    }
}

impl MeasuredGroupLayout for Layout {
    fn measure(
        &self,
        _children: &[&Node],
        available_width: Option<f32>,
        fonts: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        let content = self.content(available_width.unwrap_or(self.max_width), fonts);
        (content.width, content.height)
    }

    fn place(
        &self,
        _children: &[&Node],
        (width, height): (f32, f32),
        fonts: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        let content = self.content(width, fonts);
        let label_width = content.label_width;
        let label_height = content.label_height;
        let icon = content.icon;
        let (label, artwork) = if content.vertical {
            let y = (height - label_height - content.extra) / 2.;
            let after = matches!(self.icon_side, Some(IconSide::Trailing));
            let label_y = if after { y } else { y + content.extra };
            let art_y = if after {
                y + label_height + self.tokens.gap
            } else {
                y
            };
            (
                Rect::new(
                    (width - label_width) / 2.,
                    label_y,
                    label_width,
                    label_height,
                ),
                Rect::new((width - icon) / 2., art_y, icon, icon),
            )
        } else {
            let art_left = self.art_left();
            let space = (width - label_width - content.extra).max(0.);
            // Reduce both insets equally until the smaller one reaches zero.
            let icon_inset =
                ((space + self.icon_padding - self.label_padding) / 2.).clamp(0., space);
            let start = if art_left {
                icon_inset
            } else {
                space - icon_inset
            };
            let (label_x, icon_x) = if art_left {
                (start + content.extra, start)
            } else {
                (start, start + label_width + self.tokens.gap)
            };
            (
                Rect::new(
                    label_x,
                    (height - label_height) / 2.,
                    label_width,
                    label_height,
                ),
                Rect::new(icon_x, (height - icon) / 2., icon, icon),
            )
        };
        let mut result = vec![label];
        if self.icon_side.is_some() {
            result.push(artwork);
        }
        result
    }
}

#[derive(Debug)]
struct ButtonLayout(Layout, bool, f32);

impl MeasuredGroupLayout for ButtonLayout {
    fn places_measured_groups(&self) -> bool {
        true
    }

    fn measure(
        &self,
        _children: &[&Node],
        available_width: Option<f32>,
        fonts: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        let limit = available_width
            .unwrap_or(self.0.max_width)
            .min(self.0.max_width);
        let min_target = self.2;
        let content = self.0.content(limit.max(min_target), fonts);
        (
            content.width.max(min_target),
            content.height.max(min_target),
        )
    }

    fn place(
        &self,
        _children: &[&Node],
        (width, height): (f32, f32),
        fonts: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        let content = self.0.content(width, fonts);
        let x = (width - content.width) / 2.;
        let y = (height - content.height) / 2.;
        let mut rects = vec![
            Rect::new(x, y, content.width, content.height),
            Rect::new(
                x - FOCUS_OUTSET,
                y - FOCUS_OUTSET,
                content.width + 2. * FOCUS_OUTSET,
                content.height + 2. * FOCUS_OUTSET,
            ),
        ];
        if self.1 {
            rects.push(Rect::new(x, y, content.width, content.height));
        }
        rects
    }
}
