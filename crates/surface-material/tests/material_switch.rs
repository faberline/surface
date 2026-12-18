use surface::{
    Align, Color, ExtendedDisplayList, ExtendedPaintOp, Length, Node, PaintOp, Rect, Role, Style,
    TextAlignment,
};
use surface_app::{
    AccessibilityActivationResult, AnimationFrame, AppError, Application, DisplayContrast, Event,
    FastEffectsColor, FrameInput, FramePress, InputAnimationUpdate, Key, KeyPress, Modifiers,
    Runtime, SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, ChoiceState, Elevation, SwitchDragEvent, SwitchDragState, SwitchIcons,
    SwitchMotion, SwitchOptions, Theme, VectorIcon,
};
use surface_wgpu::TextSystem;

const NAME: &str = "接收專案更新與通知";
const FULL_LABEL: &str = "接收這個專案的訊息與更新通知";
const ID: &str = "settings";
const TRACK: &str = "settings-track";
const HANDLE: &str = "settings-handle";
const ICON: &str = "settings-icon";
const RING: &str = "settings-focus-ring";
const LAYER: &str = "settings-state-layer";
const LABEL: &str = "settings-label";

#[derive(Clone, Copy)]
enum Message {
    Change(bool),
    Authored(bool),
    Enabled(bool),
    Contrast(DisplayContrast),
    Drag(SwitchDragEvent),
    Noop,
}

struct Model {
    choice: ChoiceState,
    config: usize,
    dark: bool,
    rtl: bool,
    enlarged: bool,
    accept: bool,
    contrast: Option<DisplayContrast>,
    drag_enabled: bool,
    drag: SwitchDragState,
    drag_events: Vec<SwitchDragEvent>,
    messages: Vec<bool>,
    icons: [VectorIcon; 2],
    motion: SwitchMotion,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            choice: ChoiceState::default(),
            config: 0,
            dark: false,
            rtl: false,
            enlarged: false,
            accept: true,
            contrast: None,
            drag_enabled: false,
            drag: SwitchDragState::new(),
            drag_events: Vec::new(),
            messages: Vec::new(),
            icons: [
                VectorIcon::new([[2., 2.], [22., 2.], [2., 22.]]).unwrap(),
                VectorIcon::new([[2., 2.], [22., 2.], [22., 22.]]).unwrap(),
            ],
            motion: SwitchMotion::new(),
        }
    }
}

impl Model {
    fn theme(&self) -> Theme {
        if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        }
    }
}

fn options(
    icons: &[VectorIcon; 2],
    config: usize,
    choice: ChoiceState,
    rtl: bool,
    enlarged: bool,
) -> SwitchOptions<'_> {
    SwitchOptions {
        id: ID,
        label: if enlarged { FULL_LABEL } else { "通知" },
        name: Some(NAME),
        state: choice,
        icons: match config {
            1 => SwitchIcons::Selected(&icons[1]),
            2 => SwitchIcons::Both {
                unselected: &icons[0],
                selected: &icons[1],
            },
            _ => SwitchIcons::None,
        },
        direction: if rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        },
        text_scale: if enlarged { 2. } else { 1. },
    }
}

impl Application for Model {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Change(checked) => {
                self.messages.push(checked);
                if self.accept {
                    self.choice.selected = checked;
                }
            }
            Message::Authored(checked) => self.choice.selected = checked,
            Message::Enabled(enabled) => self.choice.disabled = !enabled,
            Message::Contrast(contrast) => self.contrast = Some(contrast),
            Message::Drag(event) => self.drag_events.push(event),
            Message::Noop => (),
        }
    }

    fn text_scale(&self) -> f32 {
        if self.enlarged {
            2.
        } else {
            1.
        }
    }

    fn observes_frame_input(&self) -> bool {
        true
    }

    fn animation_frame_with_press_detail(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        _: Option<&str>,
        press: Option<FramePress<'_>>,
        hovered: Option<&str>,
    ) -> InputAnimationUpdate {
        let options = options(
            &self.icons,
            self.config,
            self.choice,
            self.rtl,
            self.enlarged,
        );
        InputAnimationUpdate {
            animation: self.motion.advance(options, &frame, &input, press, hovered),
            suppress_touch_activation: false,
        }
    }

    fn view(&self) -> View<Message> {
        let theme = self.theme();
        let options = options(
            &self.icons,
            self.config,
            self.choice,
            self.rtl,
            self.enlarged,
        );
        let switch = if self.drag_enabled {
            if let Some(contrast) = self.contrast {
                theme.switch_with_options_and_drag_and_display_contrast(
                    options,
                    &self.motion,
                    &self.drag,
                    Message::Change,
                    Message::Drag,
                    contrast,
                )
            } else {
                theme.switch_with_options_and_drag(
                    options,
                    &self.motion,
                    &self.drag,
                    Message::Change,
                    Message::Drag,
                )
            }
        } else if let Some(contrast) = self.contrast {
            theme.switch_with_options_and_display_contrast(
                options,
                &self.motion,
                Message::Change,
                contrast,
            )
        } else {
            theme.switch_with_options(options, &self.motion, Message::Change)
        };
        View::new(Node::new(Role::Window, "Settings"))
            .children([switch, theme.button("after", "返回", Message::Noop)])
    }
}

fn paint(runtime: &mut Runtime<Model>, text: &mut TextSystem, t: f64) -> ExtendedDisplayList {
    runtime.set_time(t);
    runtime.render_extended(320., 300., text).unwrap()
}

fn node<'a>(runtime: &'a Runtime<Model>, key: &str) -> &'a Node {
    runtime
        .dom()
        .get(runtime.dom().by_id(key).unwrap())
        .unwrap()
}

fn bounds(runtime: &Runtime<Model>, key: &str) -> Rect {
    runtime.computed().unwrap().nodes[runtime.dom().by_id(key).unwrap().index()].bounds
}

fn center(bounds: Rect) -> (f32, f32) {
    (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.)
}

fn track_center(runtime: &Runtime<Model>) -> f32 {
    center(bounds(runtime, HANDLE)).0 - bounds(runtime, TRACK).x
}

fn quad(list: &ExtendedDisplayList, bounds: Rect, ink: Color, radius: f32) -> bool {
    list.ops().iter().any(|op| {
        matches!(
            op, ExtendedPaintOp::Legacy(PaintOp::Quad { rect, color, radius: r, .. })
                if *rect == bounds && *color == ink && *r == radius
        )
    })
}

fn stroke(list: &ExtendedDisplayList, bounds: Rect, ink: Color, width: f32) -> bool {
    list.ops().iter().any(|op| {
        matches!(
            op,
            ExtendedPaintOp::Legacy(PaintOp::Stroke { rect, color, width: stroke_width, .. })
                if *rect == bounds && *color == ink && *stroke_width == width
        )
    })
}

#[test]
fn exact_off_on_and_three_icon_configurations_keep_the_same_track() {
    for dark in [false, true] {
        for rtl in [false, true] {
            for config in 0..3 {
                for selected in [false, true] {
                    let mut runtime = Runtime::new(Model {
                        dark,
                        rtl,
                        config,
                        choice: ChoiceState {
                            selected,
                            disabled: false,
                        },
                        ..Model::default()
                    })
                    .unwrap();
                    let list = paint(&mut runtime, &mut TextSystem::default(), 0.);
                    let theme = runtime.app().theme();
                    let track = bounds(&runtime, TRACK);
                    let handle = bounds(&runtime, HANDLE);
                    let label = bounds(&runtime, LABEL);
                    let focus = bounds(&runtime, RING);
                    let diameter = if selected || config == 2 { 24. } else { 16. };
                    let track_ink = if selected {
                        theme.colors.primary
                    } else {
                        theme.colors.surface_container_highest
                    };
                    let handle_ink = if selected {
                        theme.colors.on_primary
                    } else {
                        theme.colors.outline
                    };
                    assert_eq!((track.width, track.height), (52., 32.));
                    assert_eq!((handle.width, handle.height), (diameter, diameter));
                    assert_eq!(node(&runtime, TRACK).style().border_width, 2.);
                    assert_eq!(
                        node(&runtime, TRACK).style().border_color,
                        if selected {
                            Color::TRANSPARENT
                        } else {
                            theme.colors.outline
                        }
                    );
                    assert_eq!(
                        node(&runtime, HANDLE).box_shadow_layers(),
                        theme.elevation(Elevation::Level0)
                    );
                    assert_eq!(
                        track_center(&runtime),
                        if selected == rtl { 16. } else { 36. }
                    );
                    assert_eq!(center(track).1, center(handle).1);
                    assert_eq!(
                        bounds(&runtime, LAYER),
                        Rect::new(center(handle).0 - 20., center(track).1 - 20., 40., 40.)
                    );
                    assert_eq!(focus, Rect::new(track.x - 5., track.y - 5., 62., 42.));
                    assert!(quad(&list, track, track_ink, 16.));
                    assert!(quad(&list, handle, handle_ink, diameter / 2.));
                    assert_eq!(
                        node(&runtime, LABEL).style().foreground,
                        theme.colors.on_surface
                    );
                    assert!(if rtl {
                        label.x > track.x + track.width
                    } else {
                        label.x + label.width < track.x
                    });
                    if config == 2 || (config == 1 && selected) {
                        let icon = bounds(&runtime, ICON);
                        let ink = if selected {
                            theme.colors.primary
                        } else {
                            theme.colors.surface_container_highest
                        };
                        assert_eq!((icon.width, icon.height), (16., 16.));
                        assert_eq!(center(icon), center(handle));
                        assert!(list
                            .ops()
                            .iter()
                            .any(|op| matches!(op, ExtendedPaintOp::FillPath(path)
                            if path.color() == ink && path.rect().intersect(icon) == path.rect())));
                    } else {
                        assert!(runtime.dom().by_id(ICON).is_none());
                    }
                }
            }
        }
    }
}

fn host_colors(
    selected_item: Option<SystemColorPair>,
) -> (DisplayContrast, SystemColorPair, SystemColorPair, Color) {
    let canvas = SystemColorPair {
        background: Color::rgb(12, 24, 36),
        foreground: Color::rgb(240, 232, 224),
    };
    let selected = SystemColorPair {
        background: Color::rgb(32, 88, 144),
        foreground: Color::rgb(252, 240, 220),
    };
    let disabled = Color::rgb(168, 176, 184);
    let button = SystemColorPair {
        background: Color::rgb(48, 52, 56),
        foreground: Color::rgb(244, 244, 244),
    };
    let highlight = SystemColorPair {
        background: Color::rgb(80, 32, 112),
        foreground: Color::rgb(255, 255, 255),
    };
    let mut colors =
        SystemContrastColors::new(canvas, button, highlight).with_disabled_text(disabled);
    if let Some(selected) = selected_item {
        colors = colors.with_selected_item(selected);
    }
    (DisplayContrast::Forced(colors), canvas, selected, disabled)
}

#[test]
fn forced_palette_pairs_switch_art_and_keeps_disabled_state_and_legacy_paint() {
    let (_, canvas, selected, disabled_ink) = host_colors(None);
    let (forced, _, _, _) = host_colors(Some(selected));
    let mut text = TextSystem::default();

    let mut selected_runtime = Runtime::new(Model {
        config: 1,
        choice: ChoiceState {
            selected: true,
            disabled: false,
        },
        contrast: Some(forced),
        ..Model::default()
    })
    .unwrap();
    let selected_list = paint(&mut selected_runtime, &mut text, 0.);
    let track = bounds(&selected_runtime, TRACK);
    let handle = bounds(&selected_runtime, HANDLE);
    let icon = bounds(&selected_runtime, ICON);
    assert_eq!((track.width, track.height), (52., 32.));
    assert_eq!((handle.width, handle.height), (24., 24.));
    assert_eq!(track_center(&selected_runtime), 36.);
    assert!(quad(&selected_list, track, selected.background, 16.));
    assert!(quad(&selected_list, handle, selected.foreground, 12.));
    assert_eq!(
        node(&selected_runtime, TRACK).style().border_color,
        Color::TRANSPARENT
    );
    assert!(selected_list.ops().iter().any(|op| matches!(
        op,
        ExtendedPaintOp::FillPath(path)
            if path.color() == selected.background && path.rect().intersect(icon) == path.rect()
    )));
    assert_eq!(
        node(&selected_runtime, LABEL).style().foreground,
        canvas.foreground
    );
    assert_eq!(node(&selected_runtime, TRACK).style().transition, None);
    assert_eq!(node(&selected_runtime, HANDLE).style().transition, None);
    assert_eq!(
        node(&selected_runtime, LAYER).style().state_layer,
        Color::TRANSPARENT
    );
    selected_runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    let focused = paint(&mut selected_runtime, &mut text, 4.);
    assert_eq!(selected_runtime.focused(), Some(ID));
    assert_eq!(
        node(&selected_runtime, RING).style().border_color,
        canvas.foreground
    );
    assert!(stroke(
        &focused,
        bounds(&selected_runtime, RING),
        canvas.foreground,
        3.
    ));

    let mut off_runtime = Runtime::new(Model {
        config: 2,
        choice: ChoiceState::default(),
        contrast: Some(forced),
        ..Model::default()
    })
    .unwrap();
    let off_list = paint(&mut off_runtime, &mut text, 0.);
    let off_track = bounds(&off_runtime, TRACK);
    let off_handle = bounds(&off_runtime, HANDLE);
    let off_icon = bounds(&off_runtime, ICON);
    assert!(quad(&off_list, off_track, canvas.background, 16.));
    assert!(quad(&off_list, off_handle, canvas.foreground, 12.));
    assert!(off_list.ops().iter().any(|op| matches!(
        op,
        ExtendedPaintOp::FillPath(path)
            if path.color() == canvas.background && path.rect().intersect(off_icon) == path.rect()
    )));
    assert_eq!(
        node(&off_runtime, TRACK).style().border_color,
        canvas.foreground
    );

    for selected_state in [false, true] {
        let mut disabled_runtime = Runtime::new(Model {
            config: 2,
            choice: ChoiceState {
                selected: selected_state,
                disabled: true,
            },
            contrast: Some(forced),
            ..Model::default()
        })
        .unwrap();
        let list = paint(&mut disabled_runtime, &mut text, 0.);
        let track = bounds(&disabled_runtime, TRACK);
        let handle = bounds(&disabled_runtime, HANDLE);
        let icon = bounds(&disabled_runtime, ICON);
        assert_eq!(
            node(&disabled_runtime, LABEL).style().foreground,
            disabled_ink
        );
        assert_eq!(
            node(&disabled_runtime, ID).is_checked(),
            Some(selected_state)
        );
        assert!(disabled_runtime
            .accessibility_frame()
            .unwrap()
            .node(disabled_runtime.dom().by_id(ID).unwrap())
            .unwrap()
            .node
            .is_disabled());
        assert!(disabled_runtime
            .accessibility_frame()
            .unwrap()
            .activation_target(disabled_runtime.dom().by_id(ID).unwrap())
            .is_none());
        assert!(quad(&list, track, canvas.background, 16.));
        assert!(quad(&list, handle, disabled_ink, 12.));
        assert_eq!(
            node(&disabled_runtime, TRACK).style().border_color,
            disabled_ink
        );
        assert!(list.ops().iter().any(|op| matches!(
            op,
            ExtendedPaintOp::FillPath(path)
                if path.color() == canvas.background && path.rect().intersect(icon) == path.rect()
        )));
        assert_eq!(
            node(&disabled_runtime, HANDLE).box_shadow_layers(),
            Theme::light().elevation(Elevation::Level0)
        );
    }

    let no_gray = DisplayContrast::Forced(SystemContrastColors::new(
        canvas,
        SystemColorPair {
            background: Color::rgb(48, 52, 56),
            foreground: Color::rgb(244, 244, 244),
        },
        SystemColorPair {
            background: Color::rgb(80, 32, 112),
            foreground: Color::rgb(255, 255, 255),
        },
    ));
    let mut fallback = Runtime::new(Model {
        choice: ChoiceState {
            selected: false,
            disabled: true,
        },
        contrast: Some(no_gray),
        ..Model::default()
    })
    .unwrap();
    paint(&mut fallback, &mut text, 0.);
    assert_eq!(node(&fallback, LABEL).style().foreground, canvas.foreground);
    assert_eq!(
        node(&fallback, TRACK).style().border_color,
        canvas.foreground
    );

    let mut legacy = Runtime::new(Model {
        config: 1,
        choice: ChoiceState {
            selected: true,
            disabled: false,
        },
        ..Model::default()
    })
    .unwrap();
    let legacy_list = paint(&mut legacy, &mut text, 0.);
    assert!(quad(
        &legacy_list,
        bounds(&legacy, TRACK),
        Theme::light().colors.primary,
        16.
    ));
    assert!(quad(
        &legacy_list,
        bounds(&legacy, HANDLE),
        Theme::light().colors.on_primary,
        12.
    ));
}

#[test]
fn missing_selected_pair_uses_canvas_and_live_palette_change_keeps_motion() {
    let (forced, canvas, _, _) = host_colors(None);
    let mut runtime = Runtime::new(Model {
        config: 1,
        contrast: Some(DisplayContrast::Normal),
        ..Model::default()
    })
    .unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    runtime.apply(Message::Authored(true)).unwrap();
    paint(&mut runtime, &mut text, 10.);
    paint(&mut runtime, &mut text, 45.);
    let mid = track_center(&runtime);
    assert!(mid > 16. && mid < 36.);

    runtime.apply(Message::Contrast(forced)).unwrap();
    let list = paint(&mut runtime, &mut text, 45.);
    assert_eq!(track_center(&runtime), mid);
    assert!(quad(&list, bounds(&runtime, TRACK), canvas.background, 16.));
    let handle = bounds(&runtime, HANDLE);
    assert!(handle.width > 16. && handle.width < 24.);
    assert!(quad(&list, handle, canvas.foreground, handle.width / 2.));
    assert!(list.ops().iter().any(|op| matches!(
        op,
        ExtendedPaintOp::FillPath(path)
            if path.color() == canvas.background && path.rect().intersect(bounds(&runtime, ICON)) == path.rect()
    )));
    assert_eq!(node(&runtime, TRACK).style().transition, None);
    paint(&mut runtime, &mut text, 600.);
    assert_eq!(track_center(&runtime), 36.);

    runtime
        .apply(Message::Contrast(DisplayContrast::Normal))
        .unwrap();
    paint(&mut runtime, &mut text, 600.);
    assert!(node(&runtime, TRACK).style().transition.is_some());
    let restored = paint(&mut runtime, &mut text, 1200.);
    assert!(quad(
        &restored,
        bounds(&runtime, TRACK),
        Theme::light().colors.primary,
        16.
    ));
    assert_eq!(track_center(&runtime), 36.);
    runtime.apply(Message::Authored(false)).unwrap();
    paint(&mut runtime, &mut text, 1210.);
    assert!(node(&runtime, TRACK).style().transition.is_some());
}

#[test]
fn one_stable_switch_exposes_author_owned_value_and_one_action_per_key_or_ax_press() {
    let mut runtime = Runtime::new(Model {
        accept: false,
        ..Model::default()
    })
    .unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    let id = runtime.dom().by_id(ID).unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    let target = frame.activation_target(id).unwrap();
    assert_eq!(frame.node(id).unwrap().node.role(), Role::Switch);
    assert_eq!(frame.node(id).unwrap().node.name(), NAME);
    assert_eq!(frame.node(id).unwrap().node.is_checked(), Some(false));
    assert!(frame.children(id).next().is_none());
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some(ID));
    assert!(runtime.app().messages.is_empty());
    let list = paint(&mut runtime, &mut text, 16.);
    let ring = bounds(&runtime, RING);
    assert!(list.ops().iter().any(|op| matches!(
        op, ExtendedPaintOp::Legacy(PaintOp::Stroke { rect, color, width: 3., .. })
            if *rect == ring && *color == Theme::light().colors.secondary
    )));

    for key in [Key::Enter, Key::Space] {
        let frame = runtime.accessibility_frame().unwrap();
        let focused = frame
            .focus_target(runtime.dom().by_id(ID).unwrap())
            .unwrap();
        let press = KeyPress::new(key.clone(), Modifiers::default());
        assert!(runtime
            .accessibility_key(&focused, &press, Event::Activate)
            .unwrap());
        paint(&mut runtime, &mut text, 17.);
        let focused = runtime
            .accessibility_frame()
            .unwrap()
            .focus_target(runtime.dom().by_id(ID).unwrap())
            .unwrap();
        assert!(runtime
            .accessibility_key(&focused, &press.with_repeat(true), Event::Activate)
            .unwrap());
        runtime.key_released(&key);
        paint(&mut runtime, &mut text, 17.);
        assert_eq!(node(&runtime, ID).is_checked(), Some(false));
    }
    assert_eq!(runtime.app().messages, [true, true]);
    assert_eq!(
        runtime.accessibility_activate(&target).unwrap(),
        AccessibilityActivationResult::Rejected
    );
    let target = runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(runtime.dom().by_id(ID).unwrap())
        .unwrap();
    assert_eq!(
        runtime.accessibility_activate(&target).unwrap(),
        AccessibilityActivationResult::Activated
    );
    assert_eq!(runtime.app().messages, [true, true, true]);
    assert_eq!(node(&runtime, ID).name(), NAME);
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some("after"));
}

#[test]
fn pointer_and_touch_press_grow_to_28_without_changing_the_target() {
    let mut runtime = Runtime::new(Model::default()).unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    let row = bounds(&runtime, ID);
    let (x, y) = center(bounds(&runtime, LABEL));
    let Color(r, g, b, _) = Theme::light().colors.on_surface;
    runtime.dispatch(Event::PointerMove { x, y }).unwrap();
    let hover = paint(&mut runtime, &mut text, 4.);
    assert!(quad(
        &hover,
        bounds(&runtime, LAYER),
        Color(r, g, b, 20),
        20.
    ));
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    let press = paint(&mut runtime, &mut text, 8.);
    assert_eq!(track_center(&runtime), 16.);
    assert_eq!(bounds(&runtime, HANDLE).width, 28.);
    assert_eq!(bounds(&runtime, ID), row);
    let layer = bounds(&runtime, LAYER);
    let press_ink = Color(r, g, b, 26);
    assert!(!quad(&press, layer, press_ink, 20.));
    let held = paint(&mut runtime, &mut text, 270.);
    assert!(held.ops().iter().any(|op| matches!(
        op,
        ExtendedPaintOp::FillPath(path)
            if path.color() == press_ink && path.rect().intersect(layer) == path.rect()
    )));
    assert_eq!(node(&runtime, ID).is_checked(), Some(false));
    assert!(runtime.app().messages.is_empty());
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(runtime.app().messages, [true]);
    assert_eq!(node(&runtime, ID).is_checked(), Some(true));
    paint(&mut runtime, &mut text, 300.);
    paint(&mut runtime, &mut text, 700.);
    assert_eq!(track_center(&runtime), 36.);

    let (x, y) = center(bounds(&runtime, TRACK));
    runtime.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    paint(&mut runtime, &mut text, 710.);
    assert_eq!(bounds(&runtime, HANDLE).width, 28.);
    runtime.cancel_pointer().unwrap();
    paint(&mut runtime, &mut text, 720.);
    runtime.dispatch_touch(Event::PointerUp { x, y }).unwrap();
    paint(&mut runtime, &mut text, 1100.);
    assert_eq!(bounds(&runtime, HANDLE).width, 24.);
    assert_eq!(runtime.app().messages, [true]);
    assert_eq!(node(&runtime, ID).is_checked(), Some(true));

    runtime.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch_touch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(runtime.app().messages, [true, false]);
    assert_eq!(node(&runtime, ID).is_checked(), Some(false));
    paint(&mut runtime, &mut text, 1600.);
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y: 290. }).unwrap();
    paint(&mut runtime, &mut text, 1700.);
    assert_eq!(runtime.app().messages, [true, false]);
    assert_eq!(node(&runtime, ID).is_checked(), Some(false));
}

#[test]
fn handle_color_follows_fast_effects_and_snaps_with_reduce_motion() {
    let mut runtime = Runtime::new(Model::default()).unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    let theme = Theme::light();
    let from = theme.colors.outline;
    let hover = theme.colors.on_surface_variant;
    let handle = bounds(&runtime, HANDLE);
    let (x, y) = center(handle);
    runtime.dispatch(Event::PointerMove { x, y }).unwrap();
    paint(&mut runtime, &mut text, 10.);

    let mut reference = FastEffectsColor::new(from);
    reference.sample(hover, Some(10.), false);
    let (expected, moving) = reference.sample(hover, Some(35.), false);
    assert!(moving && expected != from && expected != hover);
    let frame = paint(&mut runtime, &mut text, 35.);
    assert!(quad(&frame, handle, expected, 8.));
    assert_eq!(bounds(&runtime, HANDLE), handle);

    runtime.set_reduced_motion(true);
    assert!(quad(
        &paint(&mut runtime, &mut text, 36.),
        handle,
        hover,
        8.
    ));
}

#[test]
fn opt_in_thumb_drag_previews_and_requests_only_a_midpoint_crossing() {
    let mut runtime = Runtime::new(Model {
        drag_enabled: true,
        ..Model::default()
    })
    .unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    let handle = bounds(&runtime, HANDLE);
    let (x, y) = center(handle);

    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime
        .dispatch(Event::PointerMove { x: x + 20., y })
        .unwrap();
    paint(&mut runtime, &mut text, 16.);
    assert_eq!(runtime.app().drag.preview_center(), Some(36.));
    assert_eq!(track_center(&runtime), 36.);
    assert_eq!(bounds(&runtime, HANDLE).width, 28.);
    assert_eq!(node(&runtime, ID).is_checked(), Some(false));
    assert!(runtime.app().messages.is_empty());
    assert_eq!(runtime.app().drag_events, [SwitchDragEvent::Moved]);

    runtime
        .dispatch(Event::PointerUp { x: x + 20., y })
        .unwrap();
    assert_eq!(runtime.app().messages, [true]);
    assert_eq!(runtime.app().drag.preview_center(), None);
    paint(&mut runtime, &mut text, 300.);
    paint(&mut runtime, &mut text, 700.);
    assert_eq!(track_center(&runtime), 36.);

    let mut midpoint = Runtime::new(Model {
        drag_enabled: true,
        ..Model::default()
    })
    .unwrap();
    paint(&mut midpoint, &mut text, 0.);
    let (x, y) = center(bounds(&midpoint, HANDLE));
    midpoint.dispatch(Event::PointerDown { x, y }).unwrap();
    midpoint
        .dispatch(Event::PointerMove { x: x + 10., y })
        .unwrap();
    paint(&mut midpoint, &mut text, 16.);
    assert_eq!(midpoint.app().drag.preview_center(), Some(26.));
    midpoint
        .dispatch(Event::PointerUp { x: x + 10., y })
        .unwrap();
    assert!(midpoint.app().messages.is_empty());
    assert_eq!(
        midpoint.app().drag_events,
        [SwitchDragEvent::Moved, SwitchDragEvent::Settled]
    );
    assert_eq!(midpoint.app().drag.preview_center(), None);

    let mut rtl = Runtime::new(Model {
        rtl: true,
        drag_enabled: true,
        ..Model::default()
    })
    .unwrap();
    paint(&mut rtl, &mut text, 0.);
    let (x, y) = center(bounds(&rtl, HANDLE));
    rtl.dispatch(Event::PointerDown { x, y }).unwrap();
    rtl.dispatch(Event::PointerMove { x: x - 20., y }).unwrap();
    paint(&mut rtl, &mut text, 16.);
    assert_eq!(rtl.app().drag.preview_center(), Some(36.));
    assert_eq!(track_center(&rtl), 16.);
    rtl.dispatch(Event::PointerUp { x: x - 20., y }).unwrap();
    assert_eq!(rtl.app().messages, [true]);
}

#[test]
fn opt_in_drag_cancel_vertical_motion_and_label_drag_do_not_request_a_value() {
    let mut runtime = Runtime::new(Model {
        drag_enabled: true,
        ..Model::default()
    })
    .unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    let (x, y) = center(bounds(&runtime, HANDLE));
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime
        .dispatch(Event::PointerMove { x: x + 16., y })
        .unwrap();
    paint(&mut runtime, &mut text, 16.);
    assert_eq!(runtime.app().drag.preview_center(), Some(32.));
    runtime.cancel_pointer().unwrap();
    paint(&mut runtime, &mut text, 32.);
    assert_eq!(runtime.app().drag.preview_center(), None);
    assert_eq!(
        runtime.app().drag_events,
        [SwitchDragEvent::Moved, SwitchDragEvent::Cancelled]
    );
    assert!(runtime.app().messages.is_empty());
    assert_eq!(node(&runtime, ID).is_checked(), Some(false));
    let drag_event_count = runtime.app().drag_events.len();

    let (x, y) = center(bounds(&runtime, HANDLE));
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime
        .dispatch(Event::PointerMove { x, y: y + 40. })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp { x, y: y + 40. })
        .unwrap();
    assert!(runtime.app().messages.is_empty());
    assert_eq!(runtime.app().drag.preview_center(), None);

    let (x, y) = center(bounds(&runtime, LABEL));
    let row = bounds(&runtime, ID);
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime
        .dispatch(Event::PointerMove {
            x: row.x + row.width + 24.,
            y,
        })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp {
            x: row.x + row.width + 24.,
            y,
        })
        .unwrap();
    assert_eq!(runtime.app().drag_events.len(), drag_event_count);
    assert!(runtime.app().messages.is_empty());

    let mut disabled = Runtime::new(Model {
        drag_enabled: true,
        choice: ChoiceState {
            selected: false,
            disabled: true,
        },
        ..Model::default()
    })
    .unwrap();
    paint(&mut disabled, &mut text, 0.);
    let (x, y) = center(bounds(&disabled, HANDLE));
    disabled.dispatch(Event::PointerDown { x, y }).unwrap();
    disabled
        .dispatch(Event::PointerMove { x: x + 20., y })
        .unwrap();
    disabled
        .dispatch(Event::PointerUp { x: x + 20., y })
        .unwrap();
    assert!(disabled.app().messages.is_empty());
    assert!(disabled.app().drag_events.is_empty());
    assert_eq!(disabled.app().drag.preview_center(), None);
}

#[test]
fn opt_in_drag_keeps_one_switch_accessibility_action_and_taps() {
    let mut runtime = Runtime::new(Model {
        drag_enabled: true,
        ..Model::default()
    })
    .unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    let id = runtime.dom().by_id(ID).unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(frame.node(id).unwrap().node.role(), Role::Switch);
    let thumb = runtime.dom().by_id(HANDLE).unwrap();
    assert!(frame.focus_target(id).is_some());
    assert!(frame.activation_target(id).is_some());
    assert!(frame.focus_target(thumb).is_none());
    assert!(frame.activation_target(thumb).is_none());
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some(ID));
    runtime.dispatch(Event::Activate).unwrap();
    paint(&mut runtime, &mut text, 16.);
    assert_eq!(runtime.app().messages, [true]);
    assert_eq!(node(&runtime, ID).is_checked(), Some(true));

    let (x, y) = center(bounds(&runtime, LABEL));
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    paint(&mut runtime, &mut text, 32.);
    assert_eq!(runtime.app().messages, [true, false]);
    assert_eq!(runtime.app().drag_events, []);

    paint(&mut runtime, &mut text, 600.);
    let (x, y) = center(bounds(&runtime, HANDLE));
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    paint(&mut runtime, &mut text, 616.);
    assert_eq!(runtime.app().messages, [true, false, true]);
    assert_eq!(runtime.app().drag_events, []);
}

#[test]
fn dragged_release_respects_a_checked_value_the_caller_already_accepted() {
    let mut runtime = Runtime::new(Model {
        drag_enabled: true,
        ..Model::default()
    })
    .unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    let (x, y) = center(bounds(&runtime, HANDLE));
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    let near_selected = x + 16.;
    runtime
        .dispatch(Event::PointerMove {
            x: near_selected,
            y,
        })
        .unwrap();
    paint(&mut runtime, &mut text, 16.);
    assert_eq!(runtime.app().drag.preview_center(), Some(32.));
    assert_eq!(node(&runtime, ID).is_checked(), Some(false));

    runtime.apply(Message::Authored(true)).unwrap();
    paint(&mut runtime, &mut text, 32.);
    assert_eq!(node(&runtime, ID).is_checked(), Some(true));
    runtime
        .dispatch(Event::PointerUp {
            x: near_selected,
            y,
        })
        .unwrap();
    paint(&mut runtime, &mut text, 48.);
    assert_eq!(runtime.app().drag.preview_center(), None);
    assert_eq!(node(&runtime, ID).is_checked(), Some(true));
    assert!(runtime.app().messages.is_empty());
}

#[test]
fn disabled_has_off_and_on_paint_but_no_focus_or_action() {
    let mut text = TextSystem::default();
    for selected in [false, true] {
        let model = Model {
            config: 2,
            choice: ChoiceState {
                selected,
                disabled: true,
            },
            ..Model::default()
        };
        let theme = model.theme();
        let mut runtime = Runtime::new(model).unwrap();
        paint(&mut runtime, &mut text, 0.);
        let id = runtime.dom().by_id(ID).unwrap();
        let frame = runtime.accessibility_frame().unwrap();
        assert!(frame.node(id).unwrap().node.is_disabled());
        assert_eq!(frame.node(id).unwrap().node.is_checked(), Some(selected));
        assert!(frame.focus_target(id).is_none());
        assert!(frame.activation_target(id).is_none());
        let Color(r, g, b, _) = if selected {
            theme.colors.on_surface
        } else {
            theme.colors.surface_container_highest
        };
        assert_eq!(node(&runtime, TRACK).style().background, Color(r, g, b, 31));
        assert_eq!(
            node(&runtime, HANDLE).box_shadow_layers(),
            theme.elevation(Elevation::Level0)
        );
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        assert_eq!(runtime.focused(), Some("after"));
        let (x, y) = center(bounds(&runtime, TRACK));
        runtime.dispatch(Event::PointerDown { x, y }).unwrap();
        runtime.dispatch(Event::PointerUp { x, y }).unwrap();
        assert!(runtime.app().messages.is_empty());
        assert!(matches!(runtime.activate(ID), Err(AppError::MissingControl(id)) if id == ID));
    }
}

#[test]
fn authored_changes_animate_and_reverse_but_reduce_motion_snaps_to_exact_value() {
    let mut runtime = Runtime::new(Model::default()).unwrap();
    let mut text = TextSystem::default();
    paint(&mut runtime, &mut text, 0.);
    runtime.apply(Message::Authored(true)).unwrap();
    assert_eq!(node(&runtime, ID).is_checked(), Some(true));
    paint(&mut runtime, &mut text, 10.);
    assert_eq!(track_center(&runtime), 16.);
    paint(&mut runtime, &mut text, 45.);
    let mid = track_center(&runtime);
    assert!(mid > 16. && mid < 36.);
    runtime.apply(Message::Authored(false)).unwrap();
    paint(&mut runtime, &mut text, 45.);
    assert_eq!(track_center(&runtime), mid);
    paint(&mut runtime, &mut text, 600.);
    assert_eq!(track_center(&runtime), 16.);
    runtime.apply(Message::Authored(true)).unwrap();
    runtime.set_reduced_motion(true);
    paint(&mut runtime, &mut text, 616.);
    assert_eq!(track_center(&runtime), 36.);
    assert_eq!(bounds(&runtime, HANDLE).width, 24.);

    runtime.apply(Message::Enabled(false)).unwrap();
    paint(&mut runtime, &mut text, 616.);
    let id = runtime.dom().by_id(ID).unwrap();
    assert!(runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(id)
        .is_none());
}

#[test]
fn compact_rtl_200_percent_wraps_a_stable_full_label_after_the_fixed_track() {
    let mut runtime = Runtime::new(Model {
        dark: true,
        rtl: true,
        enlarged: true,
        ..Model::default()
    })
    .unwrap();
    let list = paint(&mut runtime, &mut TextSystem::default(), f64::NAN);
    let row = bounds(&runtime, ID);
    let label = bounds(&runtime, LABEL);
    let track = bounds(&runtime, TRACK);
    assert_eq!((track.width, track.height), (52., 32.));
    assert_eq!(track_center(&runtime), 36.);
    assert!(row.width <= 320.);
    assert!(row.height >= 96., "row: {row:?}, label: {label:?}");
    assert!(label.x >= track.x + track.width);
    assert_eq!(row.intersect(label), label);
    assert_eq!(node(&runtime, ID).name(), NAME);
    assert!(list
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::AlignedText(aligned)
        if aligned.alignment() == TextAlignment::Right &&
        matches!(aligned.run(), PaintOp::StyledText { text, style, clip, .. }
            if text == FULL_LABEL && style.font_size == 32. && style.line_height == Some(48.)
                && clip.intersect(label) == label))));
}

#[test]
fn stretched_rows_share_the_logical_trailing_edge_with_short_long_and_empty_labels() {
    struct Rows {
        rtl: bool,
        width: f32,
        labels: &'static [(&'static str, &'static str)],
        changes: Vec<&'static str>,
    }

    impl Application for Rows {
        type Message = (&'static str, bool);

        fn update(&mut self, (id, next): Self::Message) {
            assert!(next);
            self.changes.push(id);
        }

        fn view(&self) -> View<Self::Message> {
            let motion = SwitchMotion::new();
            let theme = Theme::light();
            View::new(
                Node::new(Role::Window, "Settings").styled(
                    Style::column()
                        .align(Align::Stretch)
                        .width(Length::Px(self.width)),
                ),
            )
            .children(self.labels.iter().map(|&(id, label)| {
                theme.switch_with_options(
                    SwitchOptions {
                        id,
                        label,
                        name: Some("接收通知"),
                        state: ChoiceState::default(),
                        icons: SwitchIcons::None,
                        direction: if self.rtl {
                            LayoutDirection::RightToLeft
                        } else {
                            LayoutDirection::LeftToRight
                        },
                        text_scale: 2.,
                    },
                    &motion,
                    move |next| (id, next),
                )
            }))
        }
    }

    let mut text = TextSystem::default();
    for rtl in [false, true] {
        for (width, labels) in [
            (
                272.,
                [("short", "通知"), ("long", FULL_LABEL), ("blank", "  ")].as_slice(),
            ),
            (62., [("blank", "")].as_slice()),
        ] {
            let mut runtime = Runtime::new(Rows {
                rtl,
                width,
                labels,
                changes: Vec::new(),
            })
            .unwrap();
            runtime.render_extended(320., 300., &mut text).unwrap();
            let rect = |key: &str| {
                let id = runtime.dom().by_id(key).unwrap();
                runtime.computed().unwrap().nodes[id.index()].bounds
            };
            for &(id, label) in labels {
                let row = rect(id);
                let track = rect(&format!("{id}-track"));
                let outline = rect(&format!("{id}-focus-ring"));
                let caption = rect(&format!("{id}-label"));
                assert_eq!(row.width, width);
                assert!(row.height >= 48.);
                assert_eq!((track.width, track.height), (52., 32.));
                assert_eq!(center(track).1, center(row).1);
                let expected_x = if rtl {
                    row.x + 5.
                } else {
                    row.x + row.width - 57.
                };
                assert_eq!(track.x, expected_x, "{id}, rtl={rtl}, width={width}");
                assert_eq!(row.intersect(outline), outline);
                assert_eq!(row.intersect(caption), caption);
                assert_eq!(
                    caption.width,
                    width - 62. - if label.trim().is_empty() { 0. } else { 12. }
                );
            }
            let id = labels[0].0;
            let (x, y) = center(rect(id));
            runtime.dispatch(Event::PointerDown { x, y }).unwrap();
            runtime.dispatch(Event::PointerUp { x, y }).unwrap();
            assert_eq!(runtime.app().changes, [id]);
            assert_eq!(runtime.focused(), Some(id));
        }
    }
}

#[test]
fn forced_color_drag_only_changes_the_checked_state_after_an_accepted_release() {
    let (_, canvas, selected, _) = host_colors(None);
    let (forced, ..) = host_colors(Some(selected));
    for accept in [true, false] {
        let mut rt = Runtime::new(Model {
            drag_enabled: true,
            contrast: Some(forced),
            accept,
            ..Model::default()
        })
        .unwrap();
        let mut text = TextSystem::default();
        paint(&mut rt, &mut text, 0.);
        let (x, y) = center(bounds(&rt, HANDLE));
        rt.dispatch(Event::PointerDown { x, y }).unwrap();
        rt.dispatch(Event::PointerMove { x: x + 20., y }).unwrap();
        paint(&mut rt, &mut text, 16.);
        assert_eq!(rt.app().drag.preview_center(), Some(36.));
        assert_eq!(node(&rt, ID).is_checked(), Some(false));
        assert!(rt.app().messages.is_empty());
        rt.dispatch(Event::PointerUp { x: x + 20., y }).unwrap();
        paint(&mut rt, &mut text, 32.);
        let rest = paint(&mut rt, &mut text, 600.);
        assert_eq!(rt.app().messages, [true]);
        assert_eq!(node(&rt, ID).is_checked(), Some(accept));
        assert_eq!(node(&rt, LABEL).style().foreground, canvas.foreground);
        assert_eq!(rt.app().drag.preview_center(), None);
        assert_eq!(
            quad(&rest, bounds(&rt, TRACK), selected.background, 16.),
            accept
        );
    }
}
