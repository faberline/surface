//! Material 3 Basic dialogs with separate heading, scroll body and actions.

use surface::{
    Align, Color, FontFamily, Insets, Length, MeasuredGroupLayout, Node, Rect, Role, Style,
    TextAlignment, TextMeasurer, TextScaling, TextStyle,
};
use surface_app::{DisplayContrast, ModalDismissal, SystemContrastColors, View};

use crate::{
    date_picker::{button, disabled_ink},
    shape,
    shape::LayoutDirection,
    typography, Elevation, Theme,
};

mod motion;
pub use motion::BasicDialogMotion;

const MIN_WIDTH: f32 = 280.;
const MAX_WIDTH: f32 = 560.;
const CONTENT_INSET: f32 = 24.;
const SECTION_GAP: f32 = 16.;
const ACTION_GAP: f32 = 8.;
const ACTION_SIDE_INSET: f32 = 12.;
const FILLED_ACTION_SIDE_INSET: f32 = 16.;
const ACTION_VERTICAL_INSET: f32 = 4.;
const TOUCH_TARGET: f32 = 48.;
const ACTION_FACE: f32 = 40.;
const ACTION_FACE_INSET: f32 = (TOUCH_TARGET - ACTION_FACE) / 2.;
const FOCUS_GAP: f32 = 2.;
const FOCUS_STROKE: f32 = 3.;
const HOVER: u8 = 20;
const ACTIVE: u8 = 26;

/// Names, presentation and focus for a Basic dialog.
#[derive(Clone, Copy, Debug)]
pub struct BasicDialogOptions<'a> {
    /// Stable prefix for the panel and its slots.
    pub id: &'a str,
    /// Accessible name of the dialog, including when the heading is omitted.
    pub label: &'a str,
    pub heading: Option<&'a str>,
    pub supporting: Option<&'a str>,
    pub icon: Option<&'a str>,
    /// Current window dimensions in logical pixels.
    pub window_size: (f32, f32),
    /// Preferred outer width. A Basic dialog normally uses 280 to 560 dp.
    pub preferred_width: f32,
    pub direction: LayoutDirection,
    pub dismissal: ModalDismissal,
    /// Publish an urgent alert role when the message requires attention.
    /// The dismissal policy remains a separate choice.
    pub alert: bool,
    pub initial_focus: Option<&'a str>,
    pub restore_focus_to: Option<&'a str>,
}

/// Visual treatment of the confirm action in a Basic dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BasicDialogConfirmStyle {
    /// Default text button, matching [`Theme::basic_dialog`].
    #[default]
    Text,
    /// Filled primary button with Filled button colors, 40 dp face height, and pill corners.
    Filled,
}

/// Appearance and enabled state of the confirm action in a Basic dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BasicDialogConfirmOptions {
    pub style: BasicDialogConfirmStyle,
    pub disabled: bool,
}

/// Body views and actions authored by the application.
pub struct BasicDialogContent<'a, M> {
    pub extra: Vec<View<M>>,
    /// The sole acknowledgement or the positive choice of a two-action dialog.
    pub confirm: (&'a str, M),
    pub cancel: Option<(&'a str, M)>,
    /// The application message for an allowed Escape or backdrop dismissal.
    pub on_dismiss: M,
}

impl Theme {
    /// Build a Basic dialog with a scrollable middle region. Mount it beside
    /// the page. Keep the same prefix and body IDs through resize and rebuilds.
    /// The heading and actions stay above and below the scrolling region.
    /// Action labels are measured at the current text scale before placement.
    /// The Tab order stays stable when a narrow layout stacks the actions.
    ///
    /// This reserves `{id}-layer`, `{id}-heading`, `{id}-body`,
    /// `{id}-actions`, `{id}-confirm` and `{id}-cancel`.
    pub fn basic_dialog<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
    ) -> Option<View<M>> {
        self.build_basic_dialog(
            options,
            content,
            BasicDialogConfirmOptions::default(),
            None,
            None,
            None,
        )
    }

    /// Build a Basic dialog with an explicit confirm action style and enabled state.
    pub fn basic_dialog_with_confirm<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        confirm: BasicDialogConfirmOptions,
    ) -> Option<View<M>> {
        self.build_basic_dialog(options, content, confirm, None, None, None)
    }

    /// Build a Basic dialog whose supporting text uses a custom [`FontFamily`].
    ///
    /// Heading, extra content, and actions keep [`FontFamily::Default`].
    pub fn basic_dialog_with_supporting_font<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        supporting_font: &FontFamily,
    ) -> Option<View<M>> {
        self.build_basic_dialog(
            options,
            content,
            BasicDialogConfirmOptions::default(),
            None,
            None,
            Some(supporting_font),
        )
    }

    /// Build a Basic dialog using the host display contrast colors.
    pub fn basic_dialog_with_display_contrast<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        self.build_basic_dialog(
            options,
            content,
            BasicDialogConfirmOptions::default(),
            None,
            forced_colors(contrast),
            None,
        )
    }

    /// Build a Basic dialog with confirm options using the host display contrast colors.
    pub fn basic_dialog_with_confirm_and_display_contrast<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        confirm: BasicDialogConfirmOptions,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        self.build_basic_dialog(
            options,
            content,
            confirm,
            None,
            forced_colors(contrast),
            None,
        )
    }

    /// Build a Basic dialog with a custom supporting [`FontFamily`] and display contrast colors.
    pub fn basic_dialog_with_supporting_font_and_display_contrast<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        supporting_font: &FontFamily,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        self.build_basic_dialog(
            options,
            content,
            BasicDialogConfirmOptions::default(),
            None,
            forced_colors(contrast),
            Some(supporting_font),
        )
    }

    /// Build the current live or retiring frame of a Basic dialog.
    ///
    /// Keep the same IDs and authored layer position until the exit ends.
    /// While retiring, the content only contributes to paint. The caller
    /// owns all dismissal and action messages. The fade is rendered via
    /// `Runtime::render_extended`.
    pub fn basic_dialog_with_motion<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        open: bool,
        motion: &BasicDialogMotion,
    ) -> Option<View<M>> {
        self.basic_dialog_with_confirm_and_motion(
            options,
            content,
            BasicDialogConfirmOptions::default(),
            open,
            motion,
        )
    }

    /// Build a moving Basic dialog with an explicit confirm action style and enabled state.
    pub fn basic_dialog_with_confirm_and_motion<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        confirm: BasicDialogConfirmOptions,
        open: bool,
        motion: &BasicDialogMotion,
    ) -> Option<View<M>> {
        motion
            .should_mount(open)
            .then(|| {
                self.build_basic_dialog(options, content, confirm, Some((open, motion)), None, None)
            })
            .flatten()
    }

    /// Build a moving Basic dialog whose supporting text uses a custom [`FontFamily`].
    pub fn basic_dialog_with_supporting_font_and_motion<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        supporting_font: &FontFamily,
        open: bool,
        motion: &BasicDialogMotion,
    ) -> Option<View<M>> {
        motion
            .should_mount(open)
            .then(|| {
                self.build_basic_dialog(
                    options,
                    content,
                    BasicDialogConfirmOptions::default(),
                    Some((open, motion)),
                    None,
                    Some(supporting_font),
                )
            })
            .flatten()
    }

    /// Build a moving Basic dialog using the host display contrast colors.
    pub fn basic_dialog_with_motion_and_display_contrast<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        open: bool,
        motion: &BasicDialogMotion,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        self.basic_dialog_with_confirm_motion_and_display_contrast(
            options,
            content,
            BasicDialogConfirmOptions::default(),
            open,
            motion,
            contrast,
        )
    }

    /// Build a moving Basic dialog with confirm options and host display contrast colors.
    pub fn basic_dialog_with_confirm_motion_and_display_contrast<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        confirm: BasicDialogConfirmOptions,
        open: bool,
        motion: &BasicDialogMotion,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        motion
            .should_mount(open)
            .then(|| {
                self.build_basic_dialog(
                    options,
                    content,
                    confirm,
                    Some((open, motion)),
                    forced_colors(contrast),
                    None,
                )
            })
            .flatten()
    }

    /// Build a moving Basic dialog with a custom supporting [`FontFamily`] and display contrast colors.
    pub fn basic_dialog_with_supporting_font_motion_and_display_contrast<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        supporting_font: &FontFamily,
        open: bool,
        motion: &BasicDialogMotion,
        contrast: DisplayContrast,
    ) -> Option<View<M>> {
        motion
            .should_mount(open)
            .then(|| {
                self.build_basic_dialog(
                    options,
                    content,
                    BasicDialogConfirmOptions::default(),
                    Some((open, motion)),
                    forced_colors(contrast),
                    Some(supporting_font),
                )
            })
            .flatten()
    }

    fn build_basic_dialog<M>(
        &self,
        options: BasicDialogOptions<'_>,
        content: BasicDialogContent<'_, M>,
        confirm: BasicDialogConfirmOptions,
        motion: Option<(bool, &BasicDialogMotion)>,
        forced: Option<SystemContrastColors>,
        supporting_font: Option<&FontFamily>,
    ) -> Option<View<M>> {
        let (window_width, window_height) = options.window_size;
        if [window_width, window_height, options.preferred_width]
            .into_iter()
            .any(|extent| !extent.is_finite() || extent <= 0.)
        {
            return None;
        }
        let margin_x = CONTENT_INSET.min(((window_width - MIN_WIDTH) / 2.).max(0.));
        let width = options
            .preferred_width
            .clamp(MIN_WIDTH, MAX_WIDTH)
            .min(window_width - 2. * margin_x);
        let margin_y = CONTENT_INSET.min((window_height / 8.).floor());
        let max_height = window_height - 2. * margin_y;
        let inset = CONTENT_INSET.min(width / 4.).min(max_height / 8.);
        let content_width = Length::Px(width - 2. * inset);
        let id = |suffix| format!("{}-{suffix}", options.id);
        let start = if options.direction == LayoutDirection::RightToLeft {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        };

        let mut children = Vec::new();
        if let Some(glyph) = options.icon {
            let mut icon = Style::column()
                .width(Length::Px(24.))
                .height(Length::Px(24.))
                .font_size(24.)
                .line_height(24.)
                .foreground(forced.map_or(self.colors.secondary, |c| c.canvas.foreground));
            icon.align = Align::Center;
            children.push(
                View::new(
                    Node::new(Role::Group, "")
                        .id(id("icon"))
                        .text(glyph)
                        .text_scaling(TextScaling::Fixed)
                        .styled(icon),
                )
                .without_interaction(None),
            );
            if options.heading.is_some() {
                children.push(gap(SECTION_GAP));
            }
        }
        if let Some(heading) = options.heading {
            let style = Style::column()
                .width(content_width)
                .with_text_style(typography::HEADLINE_SMALL)
                .foreground(forced.map_or(self.colors.on_surface, |c| c.canvas.foreground));
            children.push(View::new(
                Node::new(Role::Heading, heading)
                    .id(id("heading"))
                    .text(heading)
                    .text_alignment(if options.icon.is_some() {
                        TextAlignment::Center
                    } else {
                        start
                    })
                    .styled(style),
            ));
        }
        let status_text = options.supporting.filter(|text| !text.is_empty());
        let has_body = status_text.is_some() || !content.extra.is_empty();
        if has_body {
            if !children.is_empty() {
                children.push(gap(SECTION_GAP));
            }
            let supporting_style = match supporting_font {
                Some(family) if !matches!(family, FontFamily::Default) => TextStyle {
                    family: family.clone(),
                    ..typography::BODY_MEDIUM
                },
                _ => typography::BODY_MEDIUM,
            };
            let supporting = status_text.map(|text| {
                View::new(
                    Node::new(Role::Text, text)
                        .id(id("supporting"))
                        .text(text)
                        .text_alignment(start)
                        .styled(
                            Style::column()
                                .width(content_width)
                                .with_text_style(supporting_style.clone())
                                .foreground(forced.map_or(self.colors.on_surface_variant, |c| {
                                    c.canvas.foreground
                                })),
                        ),
                )
            });
            children.push(
                View::new(
                    Node::new(Role::Group, "")
                        .id(id("body"))
                        .shrink_to_fit_height()
                        .styled(
                            Style::column()
                                .width(content_width)
                                .gap(SECTION_GAP)
                                .clip(true),
                        ),
                )
                .children(supporting.into_iter().chain(content.extra))
                .vertical_touch_scroll()
                .accessibility_scroll_pages(),
            );
        }
        if !children.is_empty() {
            children.push(gap(CONTENT_INSET - ACTION_FACE_INSET));
        }
        let confirm_id = id("confirm");
        let actions = content
            .cancel
            .map(|action| {
                self.basic_dialog_action(
                    &id("cancel"),
                    action,
                    BasicDialogConfirmOptions::default(),
                    forced,
                )
            })
            .into_iter()
            .chain(std::iter::once(self.basic_dialog_action(
                &confirm_id,
                content.confirm,
                confirm,
                forced,
            )))
            .flatten();
        children.push(
            View::new(
                Node::new(Role::Group, "")
                    .id(id("actions"))
                    .styled(Style::column().width(content_width))
                    .measured_group(ActionLayout {
                        rtl: options.direction == LayoutDirection::RightToLeft,
                        filled_confirm: confirm.style == BasicDialogConfirmStyle::Filled,
                    }),
            )
            .children(actions),
        );

        let mut style = Style::column()
            .width(Length::Px(width))
            .padding(inset)
            .corners(shape::EXTRA_LARGE)
            .background(forced.map_or(self.colors.surface_container_high, |c| c.canvas.background))
            .clip(true);
        if let Some(colors) = forced {
            style = style.border(2., colors.canvas.foreground);
        }
        style.max_height = Length::Px(max_height);
        let content_alignment = if options.icon.is_some() {
            Align::Center
        } else {
            Align::Stretch
        };
        let mut panel = Node::new(Role::Dialog, options.label)
            .id(options.id)
            .tab_index(-1)
            .focus_color(forced.map_or(Color::TRANSPARENT, |c| c.canvas.foreground))
            .styled(style)
            .box_shadows(self.elevation(Elevation::Level3));
        if options.alert {
            panel = panel.alert_dialog();
        }
        if options.heading.is_some() {
            panel = panel.dialog_labelled_by_heading(id("heading"));
        }
        if status_text.is_some() {
            panel = panel.described_by_text(id("supporting"));
        }
        // Measure the content as one column so the panel follows its final
        // height and keeps the space below the actions on short dialogs.
        let content_view = View::new(
            Node::new(Role::Group, "").shrink_to_fit_height().styled(
                Style::column()
                    .width(content_width)
                    .align(content_alignment),
            ),
        )
        .children(children);
        let mut panel = View::new(panel)
            .children([content_view])
            .modal_dismissal(options.dismissal)
            .block_application_shortcuts();
        if let Some(target) = options.initial_focus {
            if !(confirm.disabled && target == confirm_id) {
                panel = panel.modal_initial_focus(target);
            }
        }
        if let Some(target) = options.restore_focus_to {
            panel = panel.modal_focus_fallback(target);
        }
        let Color(red, green, blue, _) = self.colors.scrim;
        let scrim = Color(red, green, blue, 82);
        let mut backdrop = Style::column()
            .fixed(Insets::all(0.))
            .align(Align::Center)
            .justify(Align::Center);
        backdrop.z_index = 1000;
        let backdrop_node = Node::new(Role::Group, "").id(id("layer"));
        if let Some((open, motion)) = motion {
            let panel = panel.paint_modal_panel_opacity(motion.panel_painter());
            let backdrop = backdrop_node.styled(backdrop);
            let layer = if open {
                panel.modal_with_backdrop(backdrop, content.on_dismiss)
            } else {
                panel.retiring_modal_with_backdrop(backdrop)
            };
            return Some(
                layer.paint_fill_contour(motion.scrim_painter(options.window_size, scrim)),
            );
        }
        Some(panel.modal_with_backdrop(
            backdrop_node.styled(backdrop.background(scrim)),
            content.on_dismiss,
        ))
    }

    fn basic_dialog_action<M>(
        &self,
        id: &str,
        (label, action): (&str, M),
        confirm: BasicDialogConfirmOptions,
        forced: Option<SystemContrastColors>,
    ) -> [View<M>; 2] {
        let filled = confirm.style == BasicDialogConfirmStyle::Filled;
        let disabled = confirm.disabled;
        let (ink, background) = if let Some(colors) = forced {
            if disabled {
                (
                    colors.disabled_text.unwrap_or(colors.canvas.foreground),
                    Some(colors.canvas.background),
                )
            } else {
                (colors.button.foreground, Some(colors.button.background))
            }
        } else if disabled {
            let Color(r, g, b, _) = self.colors.on_surface;
            (disabled_ink(self), filled.then_some(Color(r, g, b, 31)))
        } else if filled {
            (self.colors.on_primary, Some(self.colors.primary))
        } else {
            (self.colors.primary, None)
        };
        let message = (!disabled).then_some(action);
        [
            self.dialog_action_with_background(id, label, message, ink, background, forced, false),
            View::new(
                Node::new(Role::Group, "").text(label).styled(
                    Style::column()
                        .with_text_style(typography::LABEL_LARGE)
                        .foreground(ink),
                ),
            )
            .without_interaction(None),
        ]
    }

    pub(crate) fn dialog_action<M>(
        &self,
        id: &str,
        name: &str,
        message: Option<M>,
        ink: Color,
        forced: Option<SystemContrastColors>,
        icon_only: bool,
    ) -> View<M> {
        let background = forced.map(|colors| colors.button.background);
        self.dialog_action_with_background(id, name, message, ink, background, forced, icon_only)
    }

    #[allow(clippy::too_many_arguments)]
    fn dialog_action_with_background<M>(
        &self,
        id: &str,
        name: &str,
        message: Option<M>,
        ink: Color,
        background: Option<Color>,
        forced: Option<SystemContrastColors>,
        icon_only: bool,
    ) -> View<M> {
        let mut face = Style::column().corners(shape::FULL).state_layer(ink);
        if let Some(bg) = background {
            face = face.background(bg);
        }
        if forced.is_some() {
            face = face.border(2., ink);
        }
        let face = View::new(
            Node::new(Role::Group, "")
                .disabled(message.is_none())
                .styled(face)
                .state_layer_alphas(HOVER, ACTIVE, ACTIVE)
                .state_layer_from_parent()
                .keyboard_focus_only()
                .mouse_hover_only(),
        )
        .without_interaction(None);
        let focus = View::new(
            Node::new(Role::Group, "")
                .styled(Style::column().corners(shape::FULL))
                .focus_outline_from_parent()
                .focus_color(forced.map_or(self.colors.secondary, |c| c.canvas.foreground))
                .focus_outline_width(FOCUS_STROKE)
                .keyboard_focus_only(),
        )
        .without_interaction(None);
        let target = Node::new(Role::Button, name)
            .id(id)
            .focus_color(Color::TRANSPARENT)
            .measured_group(DialogActionLayout { icon_only })
            .press_ripple_to_first_child();
        button(target, message)
            .children([face, focus])
            .suppress_repeated_activation()
            .protect_composition_on_press()
    }
}

fn gap<M>(height: f32) -> View<M> {
    View::new(Node::new(Role::Group, "").styled(Style::column().height(Length::Px(height))))
}

#[derive(Debug)]
struct ActionLayout {
    rtl: bool,
    filled_confirm: bool,
}

impl MeasuredGroupLayout for ActionLayout {
    fn places_measured_groups(&self) -> bool {
        true
    }

    fn measure(
        &self,
        children: &[&Node],
        available_width: Option<f32>,
        fonts: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        let width = available_width.unwrap_or(MAX_WIDTH - 2. * CONTENT_INSET);
        let (_, height) = self.arrange(children, width, fonts);
        // The hit target reaches 4 dp into the bottom padding. The face
        // ends at the measured edge of the action area.
        (width, height - ACTION_FACE_INSET)
    }

    fn place(
        &self,
        children: &[&Node],
        (width, _): (f32, f32),
        fonts: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        self.arrange(children, width, fonts).0
    }
}

impl ActionLayout {
    fn arrange(
        &self,
        children: &[&Node],
        width: f32,
        fonts: &mut dyn TextMeasurer,
    ) -> (Vec<Rect>, f32) {
        let count = children.len() / 2;
        let metrics: Vec<_> = children
            .as_chunks::<2>()
            .0
            .iter()
            .enumerate()
            .map(|(index, pair)| {
                let label = pair[1];
                let text = label.text_value().unwrap_or_default();
                let style = label.style().text_style();
                let desired = fonts.measure_text(text, &style, None).0;
                let base_side = if self.filled_confirm && index + 1 == count {
                    FILLED_ACTION_SIDE_INSET
                } else {
                    ACTION_SIDE_INSET
                };
                let side = base_side.min(width / 4.);
                let button_width = (desired + 2. * side).max(TOUCH_TARGET).min(width);
                let line_width = (button_width - 2. * side).max(0.);
                let (label_width, label_height) =
                    fonts.measure_text(text, &style, Some(line_width));
                let height = (label_height + 2. * (ACTION_VERTICAL_INSET + ACTION_FACE_INSET))
                    .max(TOUCH_TARGET);
                (
                    button_width,
                    height,
                    label_width.min(line_width),
                    label_height,
                )
            })
            .collect();
        let row_width = metrics.iter().map(|item| item.0).sum::<f32>()
            + ACTION_GAP * (metrics.len() - 1) as f32;
        let row_height = metrics.iter().map(|item| item.1).fold(0., f32::max);
        let stacked = row_width > width;
        let height = if stacked {
            metrics.iter().map(|item| item.1).sum::<f32>()
        } else {
            row_height
        };
        let mut next_x = width - row_width;
        let mut placed = Vec::with_capacity(children.len());
        for (index, &(button_width, button_height, label_width, label_height)) in
            metrics.iter().enumerate()
        {
            let x = if stacked {
                width - button_width
            } else {
                next_x
            };
            let y = if stacked && index == 0 {
                metrics[1].1
            } else if stacked {
                0.
            } else {
                (row_height - button_height) / 2.
            };
            let x = if self.rtl {
                width - x - button_width
            } else {
                x
            };
            placed.push(Rect::new(x, y, button_width, button_height));
            placed.push(Rect::new(
                x + (button_width - label_width) / 2.,
                y + (button_height - label_height) / 2.,
                label_width,
                label_height,
            ));
            next_x += button_width + ACTION_GAP;
        }
        (placed, height)
    }
}

fn forced_colors(contrast: DisplayContrast) -> Option<SystemContrastColors> {
    match contrast {
        DisplayContrast::Forced(colors) => Some(colors),
        _ => None,
    }
}

#[derive(Debug)]
struct DialogActionLayout {
    icon_only: bool,
}

impl MeasuredGroupLayout for DialogActionLayout {
    fn measure(
        &self,
        _: &[&Node],
        available_width: Option<f32>,
        _: &mut dyn TextMeasurer,
    ) -> (f32, f32) {
        (available_width.unwrap_or(TOUCH_TARGET), TOUCH_TARGET)
    }

    fn place(
        &self,
        _: &[&Node],
        (width, height): (f32, f32),
        _: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        let horizontal = if self.icon_only {
            ACTION_FACE_INSET
        } else {
            0.
        };
        let outset = FOCUS_GAP + FOCUS_STROKE;
        let face_width = (width - 2. * horizontal).max(0.);
        let face_height = (height - 2. * ACTION_FACE_INSET).max(0.);
        vec![
            Rect::new(horizontal, ACTION_FACE_INSET, face_width, face_height),
            Rect::new(
                horizontal - outset,
                ACTION_FACE_INSET - outset,
                face_width + 2. * outset,
                face_height + 2. * outset,
            ),
        ]
    }
}
