//! Material Design 3 Banner component with severity roles, actions, dismiss,
//! density scaling (`0..-3`), and Expressive motion support.

use surface::{Align, Color, Corners, Edges, Length, Node, Role, Style, TextAlignment};
use surface_app::{CursorStyle, View};
use surface_material_tokens::components::banner as tok;

use crate::{
    motion::{MotionSpeed, STATE_CHANGE},
    shape::{self, LayoutDirection},
    typography, Density, MaterialSymbol, Theme, VectorIcon,
};

const FOCUS_WIDTH: f32 = surface_material_tokens::components::state::FOCUS_RING_WIDTH;

/// Semantic severity of a Material 3 banner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerSeverity {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl BannerSeverity {
    fn default_symbol(self) -> MaterialSymbol {
        match self {
            Self::Info => MaterialSymbol::Info,
            Self::Success => MaterialSymbol::CheckCircle,
            Self::Warning => MaterialSymbol::Warning,
            Self::Error => MaterialSymbol::Error,
        }
    }
}

/// An interactive text action button displayed inside a [`Theme::banner`].
pub struct BannerAction<'a, M> {
    pub id: &'a str,
    pub label: &'a str,
    pub on_press: M,
    pub disabled: bool,
}

impl<'a, M> BannerAction<'a, M> {
    pub fn new(id: &'a str, label: &'a str, on_press: M) -> Self {
        Self {
            id,
            label,
            on_press,
            disabled: false,
        }
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Configuration for [`Theme::banner`].
#[derive(Clone, Copy, Debug)]
pub struct BannerOptions<'a> {
    pub id: &'a str,
    /// Primary supporting message shown in the banner.
    pub message: &'a str,
    /// Optional concise title rendered above `message`.
    pub title: Option<&'a str>,
    pub severity: BannerSeverity,
    /// Optional custom leading icon. When `None`, a severity-matched Material Symbol is used.
    pub icon: Option<&'a VectorIcon>,
    /// Accessible name for the optional dismiss button (defaults to `"Dismiss"`).
    pub dismiss_label: Option<&'a str>,
    pub direction: LayoutDirection,
    /// Optional per-banner density override (`None` inherits `Theme.density`).
    pub density: Option<Density>,
}

impl<'a> BannerOptions<'a> {
    pub fn new(id: &'a str, message: &'a str) -> Self {
        Self {
            id,
            message,
            title: None,
            severity: BannerSeverity::Info,
            icon: None,
            dismiss_label: None,
            direction: LayoutDirection::LeftToRight,
            density: None,
        }
    }

    pub fn with_title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn with_severity(mut self, severity: BannerSeverity) -> Self {
        self.severity = severity;
        self
    }

    pub fn with_icon(mut self, icon: &'a VectorIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_dismiss_label(mut self, label: &'a str) -> Self {
        self.dismiss_label = Some(label);
        self
    }

    pub fn with_direction(mut self, direction: LayoutDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn with_density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }
}

struct BannerPalette {
    container: Color,
    border: Color,
    icon: Color,
    title: Color,
    body: Color,
    action: Color,
}

impl BannerPalette {
    fn resolve(theme: &Theme, severity: BannerSeverity) -> Self {
        let c = theme.colors;
        match severity {
            BannerSeverity::Info => Self {
                container: c.secondary_container,
                border: c.outline_variant,
                icon: c.on_secondary_container,
                title: c.on_secondary_container,
                body: c.on_secondary_container,
                action: c.primary,
            },
            BannerSeverity::Success => Self {
                container: c.primary_container,
                border: c.outline_variant,
                icon: c.on_primary_container,
                title: c.on_primary_container,
                body: c.on_primary_container,
                action: c.on_primary_container,
            },
            BannerSeverity::Warning => Self {
                container: c.tertiary_container,
                border: c.tertiary,
                icon: c.on_tertiary_container,
                title: c.on_tertiary_container,
                body: c.on_tertiary_container,
                action: c.on_tertiary_container,
            },
            BannerSeverity::Error => Self {
                container: c.error_container,
                border: c.error,
                icon: c.error,
                title: c.on_error_container,
                body: c.on_error_container,
                action: c.error,
            },
        }
    }
}

impl Theme {
    /// Build a Material 3 banner with severity role colors, leading icon,
    /// optional title, supporting message, 0–2 action buttons, and optional
    /// dismiss control.
    ///
    /// Honors two-tier density (`options.density` falling back to `self.density`),
    /// scaling min height from `52 dp` down to `36 dp`, and applies M3 Expressive
    /// spatial interaction corners on action controls (reduced-motion safe).
    pub fn banner<'a, M>(
        &self,
        options: BannerOptions<'a>,
        actions: impl IntoIterator<Item = BannerAction<'a, M>>,
        on_dismiss: Option<M>,
    ) -> View<M> {
        let density = self.effective_density(options.density);
        // The same per-density curve as the HTML `tokens.css`.
        let min_height = density.resolve(tok::DENSITY_HEIGHT);
        let pad_inline = density.scale_padding(tok::PADDING_INLINE, tok::MIN_PADDING_INLINE);
        let pad_block = density.scale_padding(tok::PADDING_BLOCK, tok::MIN_PADDING_BLOCK);
        let palette = BannerPalette::resolve(self, options.severity);
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let alignment = if rtl {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        };
        let spring = self.spatial_spring(MotionSpeed::Fast);

        let icon_art = options
            .icon
            .unwrap_or_else(|| options.severity.default_symbol().icon());
        let icon_size = if density == Density::Dense {
            20.
        } else {
            tok::ICON_SIZE
        };
        let mut icon_node = Node::new(Role::Group, "")
            .id(format!("{}-icon", options.id))
            .styled(
                Style::row()
                    .width(Length::Px(icon_size))
                    .height(Length::Px(icon_size))
                    .align(Align::Center)
                    .justify(Align::Center),
            );
        if let Some(contour) = icon_art.contour_dp(icon_size, palette.icon) {
            icon_node = icon_node.fill_contour(contour);
        }
        let leading = View::new(icon_node).without_interaction(None);

        let mut text_children = Vec::with_capacity(2);
        if let Some(title) = options.title.filter(|t| !t.trim().is_empty()) {
            text_children.push(View::new(
                Node::new(Role::Text, title)
                    .id(format!("{}-title", options.id))
                    .text(title)
                    .text_alignment(alignment)
                    .styled(
                        Style::column()
                            .with_text_style(typography::TITLE_SMALL)
                            .foreground(palette.title),
                    ),
            ));
        }
        text_children.push(View::new(
            Node::new(Role::Status, options.message)
                .id(format!("{}-message", options.id))
                .text(options.message)
                .text_alignment(alignment)
                .styled(
                    Style::column()
                        .with_text_style(typography::BODY_MEDIUM)
                        .foreground(palette.body),
                ),
        ));
        let copy = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-copy", options.id))
                .styled(Style::column().grow(1.).gap(2.)),
        )
        .children(text_children);

        let button_height = density.scale_height(
            surface_material_tokens::components::button::BASELINE_MIN_HEIGHT,
            surface_material_tokens::components::button::MIN_VISUAL_HEIGHT,
        );
        let button_target = self.hit_target_size(button_height, density);
        let mut action_views: Vec<View<M>> = Vec::new();
        for action in actions {
            let Color(r, g, b, _) = self.colors.on_surface;
            let ink = if action.disabled {
                Color(
                    r,
                    g,
                    b,
                    surface_material_tokens::components::state::DISABLED_CONTENT_ALPHA,
                )
            } else {
                palette.action
            };
            let mut btn_style = Style::row()
                .align(Align::Center)
                .justify(Align::Center)
                .padding(density.scale_padding(12., 8.))
                .corners(shape::FULL)
                .state_layer(if action.disabled {
                    Color::TRANSPARENT
                } else {
                    palette.action
                })
                .transition(STATE_CHANGE);
            btn_style.min_height = button_target;
            let mut btn_node = Node::new(Role::Button, action.label)
                .id(action.id)
                .disabled(action.disabled)
                .focus_color(self.colors.secondary)
                .focus_outline_width(FOCUS_WIDTH)
                .keyboard_focus_only()
                .state_layer_alphas(
                    surface_material_tokens::components::state::HOVER_ALPHA,
                    surface_material_tokens::components::state::FOCUS_ALPHA,
                    surface_material_tokens::components::state::PRESSED_ALPHA,
                )
                .styled(btn_style);
            if !action.disabled {
                btn_node = btn_node
                    .press_ripple(None)
                    .interaction_corners(None, Some(Corners::all(8.)), None)
                    .animate_interaction_corners_with_spring(
                        spring.stiffness(),
                        spring.damping_ratio(),
                    );
            }
            let label_view = View::new(
                Node::new(Role::Text, "")
                    .id(format!("{}-label", action.id))
                    .text(action.label)
                    .styled(
                        Style::column()
                            .with_text_style(typography::LABEL_LARGE)
                            .foreground(ink),
                    ),
            )
            .without_interaction(None);
            let mut view = View::new(btn_node).children([label_view]);
            if !action.disabled {
                view = view
                    .on_press(action.on_press)
                    .accessible_activation()
                    .suppress_repeated_activation()
                    .cursor(CursorStyle::Pointer);
            }
            action_views.push(view);
        }

        if let Some(dismiss_msg) = on_dismiss {
            let dismiss_label = options
                .dismiss_label
                .filter(|l| !l.trim().is_empty())
                .unwrap_or("Dismiss");
            let dismiss_id = format!("{}-dismiss", options.id);
            let close_size = 20.;
            let mut dismiss_style = Style::row()
                .align(Align::Center)
                .justify(Align::Center)
                .width(Length::Px(button_target))
                .height(Length::Px(button_target))
                .corners(shape::FULL)
                .state_layer(palette.icon)
                .transition(STATE_CHANGE);
            dismiss_style.min_width = button_target;
            dismiss_style.min_height = button_target;
            let mut close_icon = Node::new(Role::Group, "")
                .id(format!("{dismiss_id}-icon"))
                .styled(
                    Style::row()
                        .width(Length::Px(close_size))
                        .height(Length::Px(close_size)),
                );
            if let Some(contour) = MaterialSymbol::Close
                .icon()
                .contour_dp(close_size, palette.icon)
            {
                close_icon = close_icon.fill_contour(contour);
            }
            let dismiss_node = Node::new(Role::Button, dismiss_label)
                .id(&dismiss_id)
                .focus_color(self.colors.secondary)
                .focus_outline_width(FOCUS_WIDTH)
                .keyboard_focus_only()
                .state_layer_alphas(
                    surface_material_tokens::components::state::HOVER_ALPHA,
                    surface_material_tokens::components::state::FOCUS_ALPHA,
                    surface_material_tokens::components::state::PRESSED_ALPHA,
                )
                .press_ripple(None)
                .interaction_corners(None, Some(Corners::all(8.)), None)
                .animate_interaction_corners_with_spring(spring.stiffness(), spring.damping_ratio())
                .styled(dismiss_style);
            action_views.push(
                View::new(dismiss_node)
                    .children([View::new(close_icon).without_interaction(None)])
                    .on_press(dismiss_msg)
                    .accessible_activation()
                    .suppress_repeated_activation()
                    .cursor(CursorStyle::Pointer),
            );
        }

        let mut root_children = vec![leading, copy];
        if !action_views.is_empty() {
            let mut actions_node = Node::new(Role::Group, "")
                .id(format!("{}-actions", options.id))
                .styled(Style::row().align(Align::Center).gap(tok::ACTION_GAP));
            if rtl {
                actions_node = actions_node.reverse_row();
            }
            root_children.push(View::new(actions_node).children(action_views));
        }

        let mut container_style = Style::row()
            .width(Length::Percent(1.))
            .align(Align::Center)
            .gap(tok::GAP)
            .padding_edges(Edges::new(pad_inline, pad_block, pad_inline, pad_block))
            .corners(Corners::all(tok::CORNER_RADIUS))
            .background(palette.container)
            .border(tok::BORDER_WIDTH, palette.border)
            .foreground(palette.body)
            .transition(STATE_CHANGE);
        container_style.min_height = min_height;
        let accessible_name = options.title.unwrap_or(options.message);
        let mut root_node = Node::new(Role::Group, accessible_name)
            .id(options.id)
            .styled(container_style);
        if rtl {
            root_node = root_node.reverse_row();
        }
        View::new(root_node).children(root_children)
    }
}
