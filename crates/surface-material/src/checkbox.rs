//! Material 3 checkboxes with caller-owned state and a retained vector mark.

use surface::{Align, Color, Corners, FillContour, Insets, Length, Node, Role, Style};
use surface::{TextAlignment, TextScaling};
use surface_app::{
    AnimationFrame, AnimationUpdate, CursorStyle, DisplayContrast, FrameInput, FramePress,
    FramePressPhase, SystemColorPair, ToggleMotion, ToggleSpring, View,
};

use crate::{
    motion::STATE_CHANGE,
    shape::{self, LayoutDirection},
    typography, CheckValue, Theme,
};

const BOX_SIZE: f32 = 18.;
const BOX_RADIUS: f32 = 2.;
const OUTLINE: f32 = 2.;
const LAYER_SIZE: f32 = 40.;
const FOCUS_STROKE: f32 = 3.;
const FOCUS_GAP: f32 = 2.;
const VISUAL_SIZE: f32 = LAYER_SIZE + 2. * (FOCUS_STROKE + FOCUS_GAP);
const LAYER_INSET: f32 = (VISUAL_SIZE - LAYER_SIZE) / 2.;
const DISABLED_ALPHA: u8 = 97;
const HOVER_ALPHA: u8 = 20;
const FOCUS_ALPHA: u8 = 26;
const PRESS_ALPHA: u8 = 26;

/// One named, controlled checkbox. The adjacent label shares the hit target.
#[derive(Clone, Copy, Debug)]
pub struct CheckboxOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    /// A name for assistive technology. An omitted or blank name uses the label.
    pub name: Option<&'a str>,
    pub value: CheckValue,
    pub disabled: bool,
    pub error: bool,
    /// Stable ID of visible supporting text rendered by the caller.
    /// Used when `error` is true.
    pub error_description: Option<&'a str>,
    pub direction: LayoutDirection,
    /// Scale the wrapping label. The artwork and minimum target stay fixed.
    pub text_scale: f32,
}

impl CheckboxOptions<'_> {
    fn selected(self) -> bool {
        self.value != CheckValue::Unchecked
    }
}

/// Presented vector mark and interaction. Checked state is always caller-owned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckboxPose {
    /// How much of the tick or dash path to draw, from 0 to 1.
    pub mark_progress: f32,
    /// 0 is a tick, 1 is a dash. Intermediate values move the elbow.
    pub mixed_fraction: f32,
    pub hovered: bool,
    /// The keyboard or an assistive action made focus feedback visible.
    pub focused: bool,
    pub pressed: bool,
}

impl CheckboxPose {
    fn rest(options: CheckboxOptions<'_>) -> Self {
        Self {
            mark_progress: if options.selected() { 1. } else { 0. },
            mixed_fraction: if options.value == CheckValue::Mixed {
                1.
            } else {
                0.
            },
            hovered: false,
            focused: false,
            pressed: false,
        }
    }

    fn interacting(self) -> bool {
        self.hovered || self.focused || self.pressed
    }
}

/// Retain one controller for each stable Checkbox ID.
#[derive(Default)]
pub struct CheckboxMotion {
    tracks: Option<(ToggleMotion, ToggleMotion)>,
    shown: Option<CheckboxPose>,
    last_time: Option<f64>,
}

impl CheckboxMotion {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pose(&self, options: CheckboxOptions<'_>) -> CheckboxPose {
        if options.disabled {
            CheckboxPose::rest(options)
        } else {
            self.shown.unwrap_or_else(|| CheckboxPose::rest(options))
        }
    }

    /// Advance in `Application::animation_frame_with_press_detail`, with
    /// `Application::observes_frame_input` enabled. Missing time, disabled or
    /// unmounted controls, and Reduce Motion use exact endpoints.
    pub fn advance(
        &mut self,
        options: CheckboxOptions<'_>,
        frame: &AnimationFrame<'_>,
        input: &FrameInput<'_>,
        press: Option<FramePress<'_>>,
        hovered: Option<&str>,
    ) -> AnimationUpdate {
        let previous = self.pose(options);
        let mut pose = CheckboxPose::rest(options);
        let enabled = !options.disabled
            && frame.dom.by_id(options.id).is_some_and(|id| {
                frame
                    .dom
                    .get(id)
                    .is_ok_and(|node| node.role() == Role::Checkbox && !node.is_disabled())
            });
        if enabled {
            pose.hovered = hovered == Some(options.id);
            pose.focused = frame.dom.keyboard_focus_visible() && input.focused == Some(options.id);
            pose.pressed = press.is_some_and(|event| {
                event.id == options.id && event.phase == FramePressPhase::Held
            });
        }
        let clock = frame
            .now_ms
            .filter(|time| time.is_finite() && enabled && !frame.reduced_motion)
            .map(|time| time.max(self.last_time.unwrap_or(time)));
        let mut request_next = false;
        if let Some(now) = clock {
            let selected = options.selected();
            let indeterminate = options.value == CheckValue::Mixed;
            let (draw, shape) = self.tracks.get_or_insert_with(|| {
                (
                    ToggleMotion::new(selected),
                    ToggleMotion::new(indeterminate),
                )
            });
            let (mark_progress, drawing) = draw.sample(
                selected,
                Some(now),
                false,
                ToggleSpring::StandardDefaultSpatial,
            );
            // Changing from empty to a mixed selection starts with a dash.
            // Preserve the current shape while erasing a selected mark.
            if selected && previous.mark_progress == 0. {
                *shape = ToggleMotion::new(indeterminate);
            }
            let (mixed_fraction, shaping) = if selected {
                shape.sample(
                    indeterminate,
                    Some(now),
                    false,
                    ToggleSpring::StandardDefaultSpatial,
                )
            } else {
                (previous.mixed_fraction, false)
            };
            pose.mark_progress = mark_progress;
            pose.mixed_fraction = if mark_progress == 0. && !selected && !drawing {
                0.
            } else {
                mixed_fraction
            };
            request_next = drawing || shaping;
        } else {
            self.tracks = None;
        }
        self.shown = Some(pose);
        self.last_time = clock;
        AnimationUpdate {
            rebuild: pose != previous,
            request_next,
        }
    }
}

impl Theme {
    /// Build a Material 3 checkbox. Checked requests Unchecked, while
    /// Unchecked and Mixed request Checked. The caller accepts by changing
    /// its value. An enabled checkbox owns one pointer and keyboard target.
    pub fn checkbox_with_options<M>(
        &self,
        options: CheckboxOptions<'_>,
        motion: &CheckboxMotion,
        on_change: impl Fn(CheckValue) -> M,
    ) -> View<M> {
        self.checkbox_with_system_colors(options, motion, on_change, None, None)
    }

    /// Build a checkbox with host colors for Forced Colors. The existing
    /// builder keeps its authored appearance. A selected-item pair colors an
    /// enabled checked or mixed box; disabled text colors disabled ink.
    /// Error keeps the Theme error pair, and unchecked boxes keep the Theme
    /// outline fallback. The original builder remains unchanged.
    pub fn checkbox_with_options_and_display_contrast<M>(
        &self,
        options: CheckboxOptions<'_>,
        motion: &CheckboxMotion,
        on_change: impl Fn(CheckValue) -> M,
        contrast: DisplayContrast,
    ) -> View<M> {
        let (selected_item, disabled_text) = match contrast {
            DisplayContrast::Forced(colors) => (colors.selected_item, colors.disabled_text),
            _ => (None, None),
        };
        self.checkbox_with_system_colors(options, motion, on_change, selected_item, disabled_text)
    }

    fn checkbox_with_system_colors<M>(
        &self,
        options: CheckboxOptions<'_>,
        motion: &CheckboxMotion,
        on_change: impl Fn(CheckValue) -> M,
        selected_item: Option<SystemColorPair>,
        disabled_text: Option<Color>,
    ) -> View<M> {
        let name = options
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(options.label);
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let gap = if options.label.trim().is_empty() {
            0.
        } else {
            8.
        };
        let visual_row = self.density.scale_height(
            surface_material_tokens::components::checkbox::ROW_HEIGHT,
            surface_material_tokens::components::checkbox::MIN_VISUAL_HEIGHT,
        );
        let target = self.hit_target_size(visual_row, self.density);
        let mut row = Style::row().align(Align::Center).gap(gap);
        row.min_width = target;
        row.min_height = target;
        let mut root = Node::new(Role::Checkbox, name)
            .id(options.id)
            .checked(options.selected())
            .mixed(options.value == CheckValue::Mixed)
            .disabled(options.disabled)
            .invalid(options.error)
            .focus_color(Color::TRANSPARENT)
            .styled(row);
        let layer_id = format!("{}-state-layer", options.id);
        if !options.disabled {
            root = root.press_ripple_to(&layer_id);
        }
        if let Some(id) = options
            .error_description
            .filter(|id| options.error && !id.trim().is_empty())
        {
            root = root.described_by_text(id);
        }
        if rtl {
            root = root.reverse_row();
        }

        let scale = if options.text_scale > 0. && (options.text_scale * 24.).is_finite() {
            options.text_scale
        } else {
            1.
        };
        let mut typography = typography::BODY_LARGE;
        typography.font_size *= scale;
        typography.line_height = typography.line_height.map(|height| height * scale);
        let label_color = if options.disabled {
            disabled_text.unwrap_or_else(|| alpha(self.colors.on_surface, DISABLED_ALPHA))
        } else {
            self.colors.on_surface
        };
        let label = View::new(
            Node::new(Role::Text, "")
                .id(format!("{}-label", options.id))
                .text(options.label)
                .text_scaling(TextScaling::Fixed)
                .text_alignment(if rtl {
                    TextAlignment::Right
                } else {
                    TextAlignment::Left
                })
                .styled(
                    Style::column()
                        .with_text_style(typography)
                        .foreground(label_color)
                        .grow(1.),
                )
                .shrink_to_fit_width(),
        )
        .without_interaction(None);
        let pose = motion.pose(options);
        let colors = self.checkbox_colors(options, pose, selected_item, disabled_text);
        // A passive direct child supplies the ripple's 40 dp circle. Its
        // inline inset follows the artwork while the row centers it beside
        // a label of any height.
        let mut inset = Insets::default();
        if rtl {
            inset.right = Length::Px(LAYER_INSET);
        } else {
            inset.left = Length::Px(LAYER_INSET);
        }
        let layer = View::new(
            Node::new(Role::Group, "")
                .id(layer_id)
                .styled(
                    Style::column()
                        .width(Length::Px(LAYER_SIZE))
                        .height(Length::Px(LAYER_SIZE))
                        .absolute(inset)
                        .corners(shape::FULL)
                        .state_layer(colors.layer),
                )
                .press_state_layer_ink(colors.press_layer)
                // The frame's hover comes from the mouse. Touch dispatch also
                // sets a paint hover during contact and may retain it on release.
                .state_layer_alphas(
                    if pose.hovered { HOVER_ALPHA } else { 0 },
                    FOCUS_ALPHA,
                    PRESS_ALPHA,
                )
                .keyboard_focus_only(),
        )
        .without_interaction(None);
        let view =
            View::new(root).children([layer, self.checkbox_art(options, pose, colors), label]);
        if options.disabled {
            view
        } else {
            let next = if options.value == CheckValue::Checked {
                CheckValue::Unchecked
            } else {
                CheckValue::Checked
            };
            view.on_press(on_change(next))
                .suppress_repeated_activation()
                .accessible_activation()
                .cursor(CursorStyle::Pointer)
        }
    }

    fn checkbox_art<M>(
        &self,
        options: CheckboxOptions<'_>,
        pose: CheckboxPose,
        colors: CheckboxColors,
    ) -> View<M> {
        let mut box_style = centered_art(BOX_SIZE)
            .corners(Corners::all(BOX_RADIUS))
            .background(colors.fill)
            .border(
                if options.selected() { 0. } else { OUTLINE },
                colors.outline,
            );
        if !options.disabled {
            box_style = box_style.transition(STATE_CHANGE);
        }
        let container = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-box", options.id))
                .styled(box_style),
        );
        let mut mark = Node::new(Role::Group, "")
            .id(format!("{}-mark", options.id))
            .styled(centered_art(BOX_SIZE));
        if let Some(contour) = mark_contour(pose, colors.mark) {
            mark = mark.fill_contour(contour);
        }
        let ring = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-focus-ring", options.id))
                .styled(centered_art(VISUAL_SIZE).corners(shape::FULL).border(
                    FOCUS_STROKE,
                    if pose.focused {
                        self.colors.secondary
                    } else {
                        Color::TRANSPARENT
                    },
                )),
        );
        View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .width(Length::Px(VISUAL_SIZE))
                    .height(Length::Px(VISUAL_SIZE)),
            ),
        )
        .children([container, View::new(mark), ring])
        .without_interaction(None)
    }

    fn checkbox_colors(
        &self,
        options: CheckboxOptions<'_>,
        pose: CheckboxPose,
        selected_item: Option<SystemColorPair>,
        disabled_text: Option<Color>,
    ) -> CheckboxColors {
        let colors = &self.colors;
        let (accent, unselected, mark, layer, press_layer) = if options.disabled {
            let dim = disabled_text.unwrap_or_else(|| alpha(colors.on_surface, DISABLED_ALPHA));
            (
                dim,
                dim,
                colors.surface,
                Color::TRANSPARENT,
                Color::TRANSPARENT,
            )
        } else if options.error {
            (
                colors.error,
                colors.error,
                colors.on_error,
                colors.error,
                colors.error,
            )
        } else {
            let (layer, press_layer) = if options.selected() {
                (colors.primary, colors.on_surface)
            } else {
                (colors.on_surface, colors.primary)
            };
            let unselected = if pose.interacting() {
                colors.on_surface
            } else {
                colors.on_surface_variant
            };
            let (accent, mark) = selected_item
                .filter(|_| options.selected())
                .map_or((colors.primary, colors.on_primary), |pair| {
                    (pair.background, pair.foreground)
                });
            (accent, unselected, mark, layer, press_layer)
        };
        if options.selected() {
            CheckboxColors {
                fill: accent,
                outline: Color::TRANSPARENT,
                mark,
                layer,
                press_layer,
            }
        } else {
            let departing_mark = if pose.mark_progress > 0. {
                mark
            } else {
                Color::TRANSPARENT
            };
            CheckboxColors {
                fill: Color::TRANSPARENT,
                outline: unselected,
                mark: departing_mark,
                layer,
                press_layer,
            }
        }
    }
}

struct CheckboxColors {
    fill: Color,
    outline: Color,
    mark: Color,
    layer: Color,
    press_layer: Color,
}

fn centered_art(size: f32) -> Style {
    let inset = (VISUAL_SIZE - size) / 2.;
    Style::column()
        .width(Length::Px(size))
        .height(Length::Px(size))
        .absolute(Insets {
            left: Length::Px(inset),
            top: Length::Px(inset),
            ..Insets::default()
        })
}

fn alpha(color: Color, opacity: u8) -> Color {
    Color(color.0, color.1, color.2, opacity.min(color.3))
}

// Stroke the measured center path with one square-capped, 2 dp vector fill.
// The endpoints stay within the 18 dp box throughout the morph.
fn mark_contour(pose: CheckboxPose, color: Color) -> Option<FillContour> {
    if pose.mark_progress <= 0. || color.3 == 0 {
        return None;
    }
    let mixed = pose.mixed_fraction;
    let left = [4.5, 9.];
    let elbow = [7.2 + 1.8 * mixed, 11.7 - 2.7 * mixed];
    let right = [13.5, 5.4 + 3.6 * mixed];
    let (first, first_length) = tangent(left, elbow);
    let (second, second_length) = tangent(elbow, right);
    let offset = (first_length + second_length) * pose.mark_progress;
    let begin = along(left, first, -1.);
    let first_normal = [-first[1], first[0]];
    if offset <= first_length {
        let end = along(left, first, offset + 1.);
        return FillContour::new(
            [
                along(begin, first_normal, 1.),
                along(end, first_normal, 1.),
                along(end, first_normal, -1.),
                along(begin, first_normal, -1.),
            ],
            color,
        );
    }
    let second_normal = [-second[1], second[0]];
    let join = [
        first_normal[0] + second_normal[0],
        first_normal[1] + second_normal[1],
    ];
    let miter = 1. / (1. + first[0] * second[0] + first[1] * second[1]);
    let end = along(elbow, second, offset - first_length + 1.);
    FillContour::new(
        [
            along(begin, first_normal, 1.),
            along(elbow, join, miter),
            along(end, second_normal, 1.),
            along(end, second_normal, -1.),
            along(elbow, join, -miter),
            along(begin, first_normal, -1.),
        ],
        color,
    )
}

fn tangent(start: [f32; 2], end: [f32; 2]) -> ([f32; 2], f32) {
    let delta = [end[0] - start[0], end[1] - start[1]];
    let length = delta[0].hypot(delta[1]);
    ([delta[0] / length, delta[1] / length], length)
}

fn along(point: [f32; 2], direction: [f32; 2], distance: f32) -> [f32; 2] {
    [
        point[0] + direction[0] * distance,
        point[1] + direction[1] * distance,
    ]
}
