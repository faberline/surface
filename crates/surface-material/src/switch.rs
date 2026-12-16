//! Material 3 switches with independently controlled state and retained motion.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use surface::{Align, Color, Insets, Length, Node, Rect, Role, Style, TextAlignment, TextScaling};
use surface_app::{
    AnimationFrame, AnimationUpdate, CursorStyle, DisplayContrast, FastEffectsColor, FrameInput,
    FramePress, FramePressPhase, HorizontalDrag, HorizontalDragSession, SpatialMotion,
    SystemContrastColors, View,
};

use crate::{
    motion::STATE_CHANGE,
    shape::{self, LayoutDirection},
    typography, ChoiceState, Theme, VectorIcon,
};

pub(crate) const TRACK_WIDTH: f32 = 52.;
pub(crate) const TRACK_HEIGHT: f32 = 32.;
pub(crate) const OUTLINE: f32 = 2.;
const OFF_CENTER: f32 = 16.;
const ON_CENTER: f32 = TRACK_WIDTH - OFF_CENTER;
pub(crate) const OFF_DIAMETER: f32 = 16.;
pub(crate) const ON_DIAMETER: f32 = 24.;
const PRESSED_DIAMETER: f32 = 28.;
const ICON_SIZE: f32 = 16.;
const STATE_LAYER: f32 = 40.;
const FOCUS_GAP: f32 = 2.;
const FOCUS_STROKE: f32 = 3.;
const FOCUS_INSET: f32 = FOCUS_GAP + FOCUS_STROKE;
const VISUAL_WIDTH: f32 = TRACK_WIDTH + 2. * FOCUS_INSET;
const VISUAL_HEIGHT: f32 = TRACK_HEIGHT + 2. * FOCUS_INSET;
const DISABLED_TRACK_ALPHA: u8 = 31;
const DISABLED_MARK_ALPHA: u8 = 97;
const HOVER_ALPHA: u8 = 20;
const FOCUS_ALPHA: u8 = 26;
const PRESS_ALPHA: u8 = 26;

/// Optional decorative artwork for the switch handle.
#[derive(Clone, Copy, Debug, Default)]
pub enum SwitchIcons<'a> {
    #[default]
    None,
    Selected(&'a VectorIcon),
    Both {
        unselected: &'a VectorIcon,
        selected: &'a VectorIcon,
    },
}

impl<'a> SwitchIcons<'a> {
    fn at(self, selected: bool) -> Option<&'a VectorIcon> {
        match (self, selected) {
            (Self::Both { selected, .. } | Self::Selected(selected), true) => Some(selected),
            (Self::Both { unselected, .. }, false) => Some(unselected),
            _ => None,
        }
    }
}

/// One controlled switch with a visible label and stable identity.
#[derive(Clone, Copy, Debug)]
pub struct SwitchOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    /// A descriptive accessible name when the visible label is ambiguous.
    /// An omitted or blank name uses the visible label.
    pub name: Option<&'a str>,
    pub state: ChoiceState,
    pub icons: SwitchIcons<'a>,
    pub direction: LayoutDirection,
    /// Scale for the wrapping label. Use the application's current setting.
    pub text_scale: f32,
}

/// The current handle geometry and accepted interaction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchPose {
    /// Handle center measured from the logical start of the 52 dp track.
    pub center: f32,
    pub diameter: f32,
    pub hovered: bool,
    /// Focus feedback is visible for keyboard and assistive input.
    pub focused: bool,
    pub pressed: bool,
}

/// A pointer-drag update that asks the application to rebuild the switch.
///
/// These updates preview the handle. They do not request a checked value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchDragEvent {
    Moved,
    Settled,
    Cancelled,
}

#[derive(Clone, Copy, Debug)]
struct DragOrigin {
    track_x: f32,
}

/// Retain one drag state per opt-in switch ID.
///
/// Pass this state to one of the `switch_with_options_and_drag` builders.
/// The switch keeps the handle preview here while the application owns the
/// checked value. `SwitchMotion` remains independent and unchanged.
#[derive(Default)]
pub struct SwitchDragState {
    session: HorizontalDragSession,
    origin: Rc<Cell<Option<DragOrigin>>>,
    preview_center: Rc<Cell<Option<f32>>>,
}

impl SwitchDragState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Return the logical handle center while a drag preview is active.
    pub fn preview_center(&self) -> Option<f32> {
        self.preview_center.get()
    }

    /// Clear a preview when its owning switch leaves the view.
    pub fn reset(&self) {
        self.origin.set(None);
        self.preview_center.set(None);
    }
}

struct SwitchDragBinding<M> {
    preview_center: Option<f32>,
    bind_thumb: Box<dyn FnOnce(View<M>) -> View<M>>,
}

impl SwitchPose {
    fn rest(options: SwitchOptions<'_>) -> Self {
        let selected = options.state.selected;
        Self {
            center: if selected { ON_CENTER } else { OFF_CENTER },
            diameter: if selected || options.icons.at(false).is_some() {
                ON_DIAMETER
            } else {
                OFF_DIAMETER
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

#[derive(Clone, Copy, PartialEq)]
struct SwitchHandlePalette {
    idle: [Color; 2],
    interacting: [Color; 2],
}

impl SwitchHandlePalette {
    fn new(theme: &Theme) -> Self {
        let colors = &theme.colors;
        Self {
            idle: [colors.outline, colors.on_primary],
            interacting: [colors.on_surface_variant, colors.primary_container],
        }
    }

    fn color(self, selected: bool, interacting: bool) -> Color {
        let colors = if interacting {
            self.interacting
        } else {
            self.idle
        };
        colors[usize::from(selected)]
    }
}

struct SwitchHandleMotion {
    palette: SwitchHandlePalette,
    spring: FastEffectsColor,
    presented: Color,
}

/// Retain one instance per stable switch ID. The application owns the checked value.
#[derive(Default)]
pub struct SwitchMotion {
    tracks: Option<(SpatialMotion, SpatialMotion)>,
    handle: RefCell<Option<Box<SwitchHandleMotion>>>,
    shown: Option<SwitchPose>,
    last_time: Option<f64>,
}

impl SwitchMotion {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pose(&self, options: SwitchOptions<'_>) -> SwitchPose {
        let shown = self.shown.unwrap_or_else(|| SwitchPose::rest(options));
        if options.state.disabled {
            SwitchPose::rest(options)
        } else {
            shown
        }
    }

    fn handle_color(&self, palette: SwitchHandlePalette, target: Color) -> Color {
        let mut handle = self.handle.borrow_mut();
        if handle.as_ref().is_none_or(|motion| {
            motion.palette != palette || (self.shown.is_none() && motion.presented != target)
        }) {
            *handle = Some(Box::new(SwitchHandleMotion {
                palette,
                spring: FastEffectsColor::new(target),
                presented: target,
            }));
        }
        handle.as_ref().map_or(target, |motion| motion.presented)
    }

    /// Advance in `Application::animation_frame_with_press_detail` when the
    /// application opts in through `Application::observes_frame_input`.
    /// The first frame, reduced motion and missing time use exact endpoints.
    pub fn advance(
        &mut self,
        options: SwitchOptions<'_>,
        frame: &AnimationFrame<'_>,
        input: &FrameInput<'_>,
        press: Option<FramePress<'_>>,
        hovered: Option<&str>,
    ) -> AnimationUpdate {
        let previous = self.pose(options);
        let mut target = SwitchPose::rest(options);
        let enabled = !options.state.disabled
            && frame.dom.by_id(options.id).is_some_and(|id| {
                frame
                    .dom
                    .get(id)
                    .is_ok_and(|node| node.role() == Role::Switch && !node.is_disabled())
            });
        if enabled {
            target.hovered = hovered == Some(options.id);
            target.focused =
                frame.dom.keyboard_focus_visible() && input.focused == Some(options.id);
            target.pressed = press.is_some_and(|event| {
                event.id == options.id && event.phase == FramePressPhase::Held
            });
        }
        if target.pressed {
            target.diameter = PRESSED_DIAMETER;
        }
        let clock = frame
            .now_ms
            .filter(|time| time.is_finite() && enabled && !frame.reduced_motion)
            .map(|time| time.max(self.last_time.unwrap_or(time)));
        let mut active = false;
        if let Some(now) = clock {
            let (center, size) = self.tracks.get_or_insert_with(|| {
                (
                    SpatialMotion::new(f64::from(target.center)),
                    SpatialMotion::new(f64::from(target.diameter)),
                )
            });
            center.aim(f64::from(target.center), now);
            if target.pressed && !previous.pressed {
                *size = SpatialMotion::new(f64::from(PRESSED_DIAMETER));
            } else {
                size.aim(f64::from(target.diameter), now);
            }
            let (x, moving) = center.advance(now);
            let (diameter, resizing) = size.advance(now);
            target.center = (x as f32).clamp(OFF_CENTER, ON_CENTER);
            target.diameter = (diameter as f32).clamp(OFF_DIAMETER, PRESSED_DIAMETER);
            active = moving || resizing;
        } else {
            self.tracks = None;
        }
        let mut ink_changed = false;
        if let Some(handle) = self.handle.get_mut() {
            let ink = handle
                .palette
                .color(options.state.selected, target.interacting());
            let (shown, moving) = handle.spring.sample(ink, clock, false);
            ink_changed = shown != handle.presented;
            handle.presented = shown;
            active |= moving;
        }
        self.shown = Some(target);
        self.last_time = clock;
        AnimationUpdate {
            rebuild: target != previous || ink_changed,
            request_next: active,
        }
    }
}

impl Theme {
    /// Build a binary switch with an independent layout and interaction target.
    ///
    /// The stable target covers the visible label and artwork. Enter, Space
    /// and a tap request the opposite checked value once. Update the options
    /// to accept the request. The component keeps the authored state until
    /// then. A disabled switch exposes its state without an activation action.
    pub fn switch_with_options<M>(
        &self,
        options: SwitchOptions<'_>,
        motion: &SwitchMotion,
        on_change: impl Fn(bool) -> M,
    ) -> View<M> {
        self.switch_with_contrast(options, motion, on_change, DisplayContrast::Normal, None)
    }

    /// Build a switch that uses the host's resolved colors in Forced Colors mode.
    ///
    /// Enabled selected switches use the optional SelectedItem pair. The Canvas
    /// pair is the fallback. Disabled switches use GrayText for the label,
    /// outline and handle when the host supplies it. Handle position always
    /// shows the checked state.
    /// The original builder keeps its authored colors.
    pub fn switch_with_options_and_display_contrast<M>(
        &self,
        options: SwitchOptions<'_>,
        motion: &SwitchMotion,
        on_change: impl Fn(bool) -> M,
        contrast: DisplayContrast,
    ) -> View<M> {
        self.switch_with_contrast(options, motion, on_change, contrast, None)
    }

    /// Build a switch whose visible thumb can be dragged horizontally.
    ///
    /// Retain one `SwitchDragState` per stable switch ID. The checked value
    /// stays caller-owned. `on_drag` asks the application to rebuild the
    /// preview; `on_change` runs once only when release crosses the midpoint.
    /// A tap on the track, label, or thumb keeps the normal switch behavior.
    pub fn switch_with_options_and_drag<M: 'static>(
        &self,
        options: SwitchOptions<'_>,
        motion: &SwitchMotion,
        drag: &SwitchDragState,
        on_change: impl Fn(bool) -> M + 'static,
        on_drag: impl Fn(SwitchDragEvent) -> M + 'static,
    ) -> View<M> {
        self.switch_with_drag_contrast(
            options,
            motion,
            drag,
            on_change,
            on_drag,
            DisplayContrast::Normal,
        )
    }

    /// Build a draggable switch that also uses the host's resolved colors.
    pub fn switch_with_options_and_drag_and_display_contrast<M: 'static>(
        &self,
        options: SwitchOptions<'_>,
        motion: &SwitchMotion,
        drag: &SwitchDragState,
        on_change: impl Fn(bool) -> M + 'static,
        on_drag: impl Fn(SwitchDragEvent) -> M + 'static,
        contrast: DisplayContrast,
    ) -> View<M> {
        self.switch_with_drag_contrast(options, motion, drag, on_change, on_drag, contrast)
    }

    fn switch_with_drag_contrast<M: 'static>(
        &self,
        options: SwitchOptions<'_>,
        motion: &SwitchMotion,
        drag: &SwitchDragState,
        on_change: impl Fn(bool) -> M + 'static,
        on_drag: impl Fn(SwitchDragEvent) -> M + 'static,
        contrast: DisplayContrast,
    ) -> View<M> {
        if options.state.disabled {
            drag.reset();
            return self.switch_with_contrast(options, motion, on_change, contrast, None);
        }

        let initial_center = motion.pose(options).center;
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let selected = options.state.selected;
        let origin = drag.origin.clone();
        let preview_center = drag.preview_center.clone();
        let change = Rc::new(on_change);
        let drag_notice = Rc::new(on_drag);
        let change_on_release = change.clone();
        let notice_on_drag = drag_notice.clone();
        let update = move |event: HorizontalDrag, handle: Rect| {
            let physical_start = if rtl {
                TRACK_WIDTH - initial_center
            } else {
                initial_center
            };
            let start = origin.get().unwrap_or_else(|| {
                let track_x = handle.x + handle.width * 0.5 - physical_start;
                let value = DragOrigin { track_x };
                origin.set(Some(value));
                value
            });
            let center_at = |delta_x: f32| {
                let physical = (handle.x + handle.width * 0.5 + delta_x - start.track_x)
                    .clamp(OFF_CENTER, TRACK_WIDTH - OFF_CENTER);
                if rtl {
                    TRACK_WIDTH - physical
                } else {
                    physical
                }
            };
            match event {
                HorizontalDrag::Move { delta_x } => {
                    preview_center.set(Some(center_at(delta_x)));
                    notice_on_drag(SwitchDragEvent::Moved)
                }
                HorizontalDrag::End { delta_x, .. } => {
                    let logical = center_at(delta_x);
                    let physical = if rtl { TRACK_WIDTH - logical } else { logical };
                    origin.set(None);
                    preview_center.set(None);
                    let midpoint = TRACK_WIDTH * 0.5;
                    let checked = if physical > midpoint {
                        !rtl
                    } else if physical < midpoint {
                        rtl
                    } else {
                        selected
                    };
                    if checked != selected {
                        change_on_release(checked)
                    } else {
                        notice_on_drag(SwitchDragEvent::Settled)
                    }
                }
                HorizontalDrag::Cancel => {
                    origin.set(None);
                    preview_center.set(None);
                    notice_on_drag(SwitchDragEvent::Cancelled)
                }
                _ => notice_on_drag(SwitchDragEvent::Settled),
            }
        };
        let session = drag.session.clone();
        let binding = SwitchDragBinding {
            preview_center: drag.preview_center(),
            bind_thumb: Box::new(move |thumb| {
                thumb.on_horizontal_drag_with_bounds(session, update)
            }),
        };
        self.switch_with_contrast(
            options,
            motion,
            move |checked| change(checked),
            contrast,
            Some(binding),
        )
    }

    fn switch_with_contrast<M>(
        &self,
        options: SwitchOptions<'_>,
        motion: &SwitchMotion,
        on_change: impl Fn(bool) -> M,
        contrast: DisplayContrast,
        drag: Option<SwitchDragBinding<M>>,
    ) -> View<M> {
        let forced = match contrast {
            DisplayContrast::Forced(colors) => Some(colors),
            _ => None,
        };
        let name = options
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(options.label);
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let gap = if options.label.trim().is_empty() {
            0.
        } else {
            12.
        };
        let visual_row = self.density.scale_height(
            surface_material_tokens::components::switch::ROW_HEIGHT,
            surface_material_tokens::components::switch::MIN_VISUAL_HEIGHT,
        );
        let mut row = Style::row().align(Align::Center).gap(gap);
        row.min_width = VISUAL_WIDTH;
        row.min_height = self.hit_target_size(visual_row, self.density);
        let mut root = Node::new(Role::Switch, name)
            .id(options.id)
            .checked(options.state.selected)
            .disabled(options.state.disabled)
            .focus_color(Color::TRANSPARENT)
            .keyboard_focus_only()
            .styled(row);
        if rtl {
            root = root.reverse_row();
        }
        let layer_id = format!("{}-state-layer", options.id);
        if !options.state.disabled && forced.is_none() {
            root = root.press_ripple_to(&layer_id);
        }

        let scale = if options.text_scale > 0. && (options.text_scale * 24.).is_finite() {
            options.text_scale
        } else {
            1.
        };
        let mut typography = typography::BODY_LARGE;
        typography.font_size *= scale;
        typography.line_height = typography.line_height.map(|height| height * scale);
        let label_color = if let Some(colors) = forced {
            if options.state.disabled {
                colors.disabled_text.unwrap_or(colors.canvas.foreground)
            } else {
                colors.canvas.foreground
            }
        } else if options.state.disabled {
            alpha(self.colors.on_surface, DISABLED_MARK_ALPHA)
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
        let mut pose = motion.pose(options);
        let preview = drag.as_ref().and_then(|binding| binding.preview_center);
        if let Some(center) = preview {
            pose.center = center;
            pose.diameter = PRESSED_DIAMETER;
            pose.pressed = true;
        }
        let mut colors = self.switch_colors(options.state, pose.interacting(), forced);
        if options.state.disabled || forced.is_some() {
            motion.handle.borrow_mut().take();
        } else if preview.is_none() {
            colors.handle = motion.handle_color(SwitchHandlePalette::new(self), colors.handle);
        }
        let [track, state_layer, artwork] =
            self.switch_art(options, pose, colors, layer_id, forced, drag);
        let view = View::new(root).children([track, state_layer, label, artwork]);
        if options.state.disabled {
            view
        } else {
            view.on_press(on_change(!options.state.selected))
                .suppress_repeated_activation()
                .accessible_activation()
                .cursor(CursorStyle::Pointer)
        }
    }

    fn switch_art<M>(
        &self,
        options: SwitchOptions<'_>,
        pose: SwitchPose,
        colors: SwitchColors,
        layer_id: String,
        forced: Option<SystemContrastColors>,
        drag: Option<SwitchDragBinding<M>>,
    ) -> [View<M>; 3] {
        let draggable = drag.is_some();
        let rtl = options.direction == LayoutDirection::RightToLeft;
        let center = if rtl {
            TRACK_WIDTH - pose.center
        } else {
            pose.center
        };
        let mut track_style = row_art(rtl, FOCUS_INSET, TRACK_WIDTH, TRACK_HEIGHT)
            .background(colors.track)
            .border(OUTLINE, colors.outline);
        if forced.is_none() && !options.state.disabled {
            track_style = track_style.transition(STATE_CHANGE);
        }
        let track = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-track", options.id))
                .styled(track_style),
        )
        .without_interaction(None);
        let layer_start = center + FOCUS_INSET - STATE_LAYER / 2.;
        let layer_inset = if rtl {
            layer_start
        } else {
            VISUAL_WIDTH - layer_start - STATE_LAYER
        };
        let state_layer = View::new(
            Node::new(Role::Group, "")
                .id(layer_id)
                .styled(
                    row_art(rtl, layer_inset, STATE_LAYER, STATE_LAYER).state_layer(colors.layer),
                )
                .state_layer_alphas(
                    if pose.hovered { HOVER_ALPHA } else { 0 },
                    FOCUS_ALPHA,
                    PRESS_ALPHA,
                )
                .keyboard_focus_only(),
        )
        .without_interaction(None);
        let handle = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-handle", options.id))
                .styled(centered_art(center, pose.diameter).background(colors.handle)),
        );
        let handle = if let Some(drag) = drag {
            (drag.bind_thumb)(handle)
        } else {
            handle.without_interaction(None)
        };
        let icon = options.icons.at(options.state.selected).and_then(|icon| {
            // During the first part of an icon-bearing transition the full
            // square may not yet fit in the circle. Keep the path inside it.
            let size = ICON_SIZE.min(pose.diameter * std::f32::consts::FRAC_1_SQRT_2);
            Some(
                View::new(
                    Node::new(Role::Group, "")
                        .id(format!("{}-icon", options.id))
                        .styled(centered_art(center, size))
                        .fill_contour(icon.contour_dp(size, colors.icon)?),
                )
                .without_interaction(None),
            )
        });
        let focus_ring = View::new(
            Node::new(Role::Group, "")
                .id(format!("{}-focus-ring", options.id))
                .styled(art_at(0., 0., VISUAL_WIDTH, VISUAL_HEIGHT).border(
                    FOCUS_STROKE,
                    if pose.focused {
                        forced.map_or(self.colors.secondary, |colors| colors.canvas.foreground)
                    } else {
                        Color::TRANSPARENT
                    },
                )),
        )
        .without_interaction(None);
        let artwork = View::new(
            Node::new(Role::Group, "").styled(
                Style::column()
                    .width(Length::Px(VISUAL_WIDTH))
                    .height(Length::Px(VISUAL_HEIGHT)),
            ),
        )
        .children([handle].into_iter().chain(icon).chain([focus_ring]));
        let artwork = if draggable {
            artwork
        } else {
            artwork.without_interaction(None)
        };
        [track, state_layer, artwork]
    }

    pub(crate) fn switch_colors(
        &self,
        state: ChoiceState,
        interacting: bool,
        forced: Option<SystemContrastColors>,
    ) -> SwitchColors {
        let colors = &self.colors;
        if let Some(host) = forced {
            let canvas = host.canvas;
            if state.selected && !state.disabled {
                if let Some(selected) = host.selected_item {
                    return SwitchColors {
                        track: selected.background,
                        outline: Color::TRANSPARENT,
                        handle: selected.foreground,
                        icon: selected.background,
                        layer: Color::TRANSPARENT,
                    };
                }
            }
            let ink = if state.disabled {
                host.disabled_text.unwrap_or(canvas.foreground)
            } else {
                canvas.foreground
            };
            return SwitchColors {
                track: canvas.background,
                outline: ink,
                handle: ink,
                icon: canvas.background,
                layer: Color::TRANSPARENT,
            };
        }
        match (state.disabled, state.selected) {
            (true, true) => SwitchColors {
                track: alpha(colors.on_surface, DISABLED_TRACK_ALPHA),
                outline: Color::TRANSPARENT,
                handle: colors.surface,
                icon: alpha(colors.on_surface, DISABLED_MARK_ALPHA),
                layer: Color::TRANSPARENT,
            },
            (true, false) => SwitchColors {
                track: alpha(colors.surface_container_highest, DISABLED_TRACK_ALPHA),
                outline: alpha(colors.on_surface, DISABLED_TRACK_ALPHA),
                handle: alpha(colors.on_surface, DISABLED_MARK_ALPHA),
                icon: alpha(colors.surface_container_highest, DISABLED_MARK_ALPHA),
                layer: Color::TRANSPARENT,
            },
            (false, selected) => {
                let handle = SwitchHandlePalette::new(self).color(selected, interacting);
                if selected {
                    SwitchColors {
                        track: colors.primary,
                        outline: Color::TRANSPARENT,
                        handle,
                        icon: colors.primary,
                        layer: colors.primary,
                    }
                } else {
                    SwitchColors {
                        track: colors.surface_container_highest,
                        outline: colors.outline,
                        handle,
                        icon: colors.surface_container_highest,
                        layer: colors.on_surface,
                    }
                }
            }
        }
    }
}

pub(crate) struct SwitchColors {
    pub(crate) track: Color,
    pub(crate) outline: Color,
    pub(crate) handle: Color,
    icon: Color,
    layer: Color,
}

fn centered_art(center: f32, size: f32) -> Style {
    art_at(
        center + FOCUS_INSET - size / 2.,
        VISUAL_HEIGHT / 2. - size / 2.,
        size,
        size,
    )
}

fn row_art(rtl: bool, inset: f32, width: f32, height: f32) -> Style {
    let mut position = Insets::default();
    if rtl {
        position.left = Length::Px(inset);
    } else {
        position.right = Length::Px(inset);
    }
    Style::column()
        .width(Length::Px(width))
        .height(Length::Px(height))
        .absolute(position)
        .corners(shape::FULL)
}

fn art_at(x: f32, y: f32, width: f32, height: f32) -> Style {
    Style::column()
        .width(Length::Px(width))
        .height(Length::Px(height))
        .absolute(Insets {
            left: Length::Px(x),
            top: Length::Px(y),
            ..Insets::default()
        })
        .corners(shape::FULL)
}

fn alpha(color: Color, opacity: u8) -> Color {
    Color(color.0, color.1, color.2, opacity)
}
