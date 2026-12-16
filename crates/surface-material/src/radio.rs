//! Material 3 radio buttons with caller-owned selection.

use surface::{
    Align, Color, Insets, Length, MeasuredGroupLayout, Node, Rect, Role, Style, TextAlignment,
    TextMeasurer, TextScaling,
};
use surface_app::{
    AnimationFrame, AnimationUpdate, CursorStyle, DisplayContrast, FrameInput, FramePress,
    FramePressPhase, SystemColorPair, ToggleMotion, ToggleSpring, View,
};

use crate::{
    motion::STATE_CHANGE,
    shape::{self, LayoutDirection},
    typography, ChoiceState, Theme,
};

const TARGET_SIZE: f32 = 48.;
const LAYER_SIZE: f32 = 40.;
const LAYER_INSET: f32 = (TARGET_SIZE - LAYER_SIZE) / 2.;
const RING_SIZE: f32 = 20.;
const RING_STROKE: f32 = 2.;
const DOT_SIZE: f32 = 10.;
const FOCUS_GAP: f32 = 2.;
const FOCUS_STROKE: f32 = 3.;
const FOCUS_SIZE: f32 = RING_SIZE + 2. * (FOCUS_GAP + FOCUS_STROKE);
const DISABLED_ALPHA: u8 = 97;
const HOVER_ALPHA: u8 = 20;
const FOCUS_ALPHA: u8 = 26;
const PRESS_ALPHA: u8 = 26;

/// A named radio option. The adjacent label shares its hit target.
#[derive(Clone, Copy, Debug)]
pub struct RadioOptions<'a> {
    pub id: &'a str,
    /// Short visible text next to the radio mark. Give each Material option
    /// a label that identifies its choice. The label shares the mark's target.
    pub label: &'a str,
    /// Override the accessible name. An omitted or blank name uses the label.
    pub name: Option<&'a str>,
    pub state: ChoiceState,
    pub direction: LayoutDirection,
    /// Scale the wrapping label while keeping the artwork and target fixed.
    pub text_scale: f32,
}

/// The layout of a radio group. A horizontal group wraps when space runs out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioGroupLayout {
    #[default]
    Vertical,
    Horizontal,
}

/// The visible layout and accessible name of a controlled radio group.
#[derive(Clone, Copy, Debug)]
pub struct RadioGroupOptions<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub direction: LayoutDirection,
    pub layout: RadioGroupLayout,
}

/// Presented radio artwork. The checked state always comes from the caller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadioPose {
    /// The fraction of the selected dot diameter currently painted.
    pub dot_fraction: f32,
    pub hovered: bool,
    /// The keyboard or an assistive action made focus feedback visible.
    pub focused: bool,
    pub pressed: bool,
}

impl RadioPose {
    fn rest(state: ChoiceState) -> Self {
        Self {
            dot_fraction: if state.selected { 1. } else { 0. },
            hovered: false,
            focused: false,
            pressed: false,
        }
    }

    fn interacting(self) -> bool {
        self.hovered || self.focused || self.pressed
    }
}

/// Retain one controller for each stable radio ID.
#[derive(Default)]
pub struct RadioMotion {
    dot: Option<ToggleMotion>,
    shown: Option<RadioPose>,
    last_time: Option<f64>,
}

impl RadioMotion {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pose(&self, options: RadioOptions<'_>) -> RadioPose {
        if options.state.disabled {
            RadioPose::rest(options.state)
        } else {
            self.shown.unwrap_or_else(|| RadioPose::rest(options.state))
        }
    }

    /// Advance from `Application::animation_frame_with_press_detail` with frame
    /// input observation enabled. An absent clock, disabled or unmounted
    /// option, or Reduce Motion settles the dot at the accepted endpoint.
    pub fn advance(
        &mut self,
        options: RadioOptions<'_>,
        frame: &AnimationFrame<'_>,
        input: &FrameInput<'_>,
        press: Option<FramePress<'_>>,
        hovered: Option<&str>,
    ) -> AnimationUpdate {
        let previous = self.pose(options);
        let mut pose = RadioPose::rest(options.state);
        let enabled = !options.state.disabled
            && frame
                .dom
                .by_id(options.id)
                .and_then(|id| frame.dom.get(id).ok())
                .is_some_and(|node| node.role() == Role::Radio && !node.is_disabled());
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
        let request_next = if let Some(now) = clock {
            let selected = options.state.selected;
            let dot = self.dot.get_or_insert_with(|| ToggleMotion::new(selected));
            let (fraction, request_next) = dot.sample(
                selected,
                Some(now),
                false,
                ToggleSpring::StandardFastSpatial,
            );
            pose.dot_fraction = fraction;
            request_next
        } else {
            self.dot = None;
            false
        };
        self.shown = Some(pose);
        self.last_time = clock;
        AnimationUpdate {
            rebuild: pose != previous,
            request_next,
        }
    }
}

impl Theme {
    /// Build one controlled radio. An enabled unselected option sends the
    /// given message on activation. The selected option remains focusable.
    pub fn radio_with_options<M>(
        &self,
        options: RadioOptions<'_>,
        motion: &RadioMotion,
        message: M,
    ) -> View<M> {
        self.radio_with_system_colors(options, motion, message, None, None)
    }

    /// Build one controlled radio using optional host colors for Forced Colors.
    /// The existing builder and `RadioOptions` keep their normal appearance.
    /// An available selected-item pair colors the checked indicator. An
    /// available disabled text color replaces the disabled ink.
    pub fn radio_with_options_and_display_contrast<M>(
        &self,
        options: RadioOptions<'_>,
        motion: &RadioMotion,
        message: M,
        contrast: DisplayContrast,
    ) -> View<M> {
        let (selected_item, disabled_text) = match contrast {
            DisplayContrast::Forced(colors) => (colors.selected_item, colors.disabled_text),
            _ => (None, None),
        };
        self.radio_with_system_colors(options, motion, message, selected_item, disabled_text)
    }

    fn radio_with_system_colors<M>(
        &self,
        options: RadioOptions<'_>,
        motion: &RadioMotion,
        message: M,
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
            surface_material_tokens::components::radio::ROW_HEIGHT,
            surface_material_tokens::components::radio::MIN_VISUAL_HEIGHT,
        );
        let target = self.hit_target_size(visual_row, self.density);
        let mut row = Style::row().align(Align::Center).gap(gap);
        row.min_width = target;
        row.max_width = Length::Percent(1.);
        row.min_height = target;
        let mut node = Node::new(Role::Radio, name)
            .id(options.id)
            .checked(options.state.selected)
            .disabled(options.state.disabled)
            .focus_color(Color::TRANSPARENT)
            .styled(row);
        let layer_id = format!("{}-state-layer", options.id);
        if !options.state.disabled {
            node = node.press_ripple_to(&layer_id);
            if options.state.selected {
                node = node.press_ripple_without_activation();
            }
        }
        if rtl {
            node = node.reverse_row();
        }
        let pose = motion.pose(options);
        let (layer_ink, press_ink) = if options.state.selected {
            (self.colors.primary, self.colors.on_surface)
        } else {
            (self.colors.on_surface, self.colors.primary)
        };
        let mut inset = Insets::default();
        if rtl {
            inset.right = Length::Px(LAYER_INSET);
        } else {
            inset.left = Length::Px(LAYER_INSET);
        }
        let layer = View::new(
            Node::new(Role::Group, "")
                .id(layer_id)
                .disabled(options.state.disabled)
                .styled(
                    Style::column()
                        .width(Length::Px(LAYER_SIZE))
                        .height(Length::Px(LAYER_SIZE))
                        .absolute(inset)
                        .corners(shape::FULL)
                        .state_layer(layer_ink),
                )
                .press_state_layer_ink(press_ink)
                // Use the mouse hover from the frame. Touch press feedback
                // must return to rest in hosts that dispatch touch directly.
                .state_layer_alphas(
                    if pose.hovered { HOVER_ALPHA } else { 0 },
                    FOCUS_ALPHA,
                    PRESS_ALPHA,
                )
                .keyboard_focus_only(),
        )
        .without_interaction(None);
        let view = View::new(node).children([
            layer,
            self.radio_art(options, pose, selected_item, disabled_text),
            self.radio_label(options, rtl, disabled_text),
        ]);
        if options.state.disabled {
            return view;
        }
        let view = view.cursor(CursorStyle::Pointer);
        if options.state.selected {
            view
        } else {
            view.on_press(message)
                .suppress_repeated_activation()
                .accessible_activation()
        }
    }

    /// Build a named, controlled group. Keep one selected child at most.
    /// The group may start with no selection. Arrows select enabled options
    /// and wrap. Enabled checked children retain the group's normal Tab entry.
    pub fn radio_group_with_options<M>(
        &self,
        options: RadioGroupOptions<'_>,
        children: impl IntoIterator<Item = View<M>>,
    ) -> View<M> {
        let horizontal = options.layout == RadioGroupLayout::Horizontal;
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let style = if horizontal {
            Style::row().wrap(true)
        } else {
            Style::column()
        };
        let mut group = Node::new(Role::RadioGroup, options.name)
            .id(options.id)
            .styled(style.gap(4.));
        if horizontal && rtl {
            group = group.reverse_row();
        }
        View::new(group).children(children).roving_radio_group(rtl)
    }

    fn radio_label<M>(
        &self,
        options: RadioOptions<'_>,
        rtl: bool,
        disabled_text: Option<Color>,
    ) -> View<M> {
        let scale = if options.text_scale > 0. && (options.text_scale * 24.).is_finite() {
            options.text_scale
        } else {
            1.
        };
        let mut text = typography::BODY_LARGE;
        text.font_size *= scale;
        text.line_height = text.line_height.map(|height| height * scale);
        let color = if options.state.disabled {
            disabled_text.unwrap_or_else(|| alpha(self.colors.on_surface, DISABLED_ALPHA))
        } else {
            self.colors.on_surface
        };
        View::new(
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
                        .with_text_style(text)
                        .foreground(color)
                        .grow(1.),
                )
                .shrink_to_fit_width(),
        )
        .without_interaction(None)
    }

    fn radio_art<M>(
        &self,
        options: RadioOptions<'_>,
        pose: RadioPose,
        selected_item: Option<SystemColorPair>,
        disabled_text: Option<Color>,
    ) -> View<M> {
        let colors = &self.colors;
        let selected = options.state.selected;
        let disabled = options.state.disabled;
        let dot_color = if disabled {
            disabled_text.unwrap_or_else(|| alpha(colors.on_surface, DISABLED_ALPHA))
        } else if selected {
            selected_item.map_or(colors.primary, |pair| pair.foreground)
        } else {
            colors.primary
        };
        let ring_color = if selected || disabled {
            if selected && !disabled {
                selected_item.map_or(dot_color, |pair| pair.background)
            } else {
                dot_color
            }
        } else if pose.interacting() {
            colors.on_surface
        } else {
            colors.on_surface_variant
        };
        let focus_color = if pose.focused {
            colors.secondary
        } else {
            Color::TRANSPARENT
        };
        let circle = || Style::column().corners(shape::FULL);
        let art = |suffix: &str, style| {
            View::new(
                Node::new(Role::Group, "")
                    .id(format!("{}-{suffix}", options.id))
                    .styled(style),
            )
        };
        let mut ring = circle().border(RING_STROKE, ring_color);
        if selected && !disabled {
            if let Some(pair) = selected_item {
                ring = ring.background(pair.background);
            }
        }
        if !disabled {
            ring = ring.transition(STATE_CHANGE);
        }
        View::new(
            Node::new(Role::Group, "")
                .styled(
                    Style::column()
                        .width(Length::Px(TARGET_SIZE))
                        .height(Length::Px(TARGET_SIZE)),
                )
                .measured_group(RadioArtwork {
                    dot_size: DOT_SIZE * pose.dot_fraction,
                }),
        )
        .children([
            art("ring", ring),
            art("dot", circle().background(dot_color)),
            art("focus-ring", circle().border(FOCUS_STROKE, focus_color)),
        ])
        .without_interaction(None)
    }
}

#[derive(Debug)]
struct RadioArtwork {
    dot_size: f32,
}

impl MeasuredGroupLayout for RadioArtwork {
    fn measure(&self, _: &[&Node], _: Option<f32>, _: &mut dyn TextMeasurer) -> (f32, f32) {
        (TARGET_SIZE, TARGET_SIZE)
    }

    fn place(
        &self,
        _: &[&Node],
        (width, height): (f32, f32),
        _: &mut dyn TextMeasurer,
    ) -> Vec<Rect> {
        [RING_SIZE, self.dot_size, FOCUS_SIZE]
            .map(|size| Rect::new((width - size) / 2., (height - size) / 2., size, size))
            .to_vec()
    }
}

fn alpha(color: Color, opacity: u8) -> Color {
    Color(color.0, color.1, color.2, opacity.min(color.3))
}
