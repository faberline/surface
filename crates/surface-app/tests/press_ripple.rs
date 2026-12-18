use surface::{
    Color, Corners, ExtendedDisplayList, ExtendedPaintOp, Insets, Length, Node, PaintOp, PathFill,
    Rect, Role, Style, TextMeasurer,
};
use surface_app::{
    AnimationFrame, Application, Event, FrameInput, FramePress, FramePressPhase,
    InputAnimationUpdate, Key, KeyPress, Modifiers, PointDragSession, Runtime, ScrollbarVisibility,
    View,
};

const ROW: &str = "row";
const INK: Color = Color::rgb(26, 44, 77);
const PRESS_INK: Color = Color::rgb(63, 35, 114);

#[derive(Clone)]
enum Message {
    Activate,
    Observe,
    Show(bool),
    Size(f32, f32),
    Role(Role),
    Open,
    Close,
}

struct App {
    observe: bool,
    passive_tab: bool,
    distinct_press_ink: bool,
    shown: bool,
    disabled: bool,
    second_button: bool,
    size: (f32, f32),
    touch_pan: bool,
    follows_width: bool,
    role: Role,
    modal: bool,
    drag: Option<PointDragSession>,
    taps: usize,
    reports: Vec<(FramePressPhase, u64)>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            observe: false,
            passive_tab: false,
            distinct_press_ink: false,
            shown: true,
            disabled: false,
            second_button: false,
            size: (240., 60.),
            touch_pan: false,
            follows_width: false,
            role: Role::Button,
            modal: false,
            drag: None,
            taps: 0,
            reports: Vec::new(),
        }
    }
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Activate => self.taps += 1,
            Message::Observe => self.observe = true,
            Message::Show(value) => self.shown = value,
            Message::Size(width, height) => self.size = (width, height),
            Message::Role(role) => self.role = role,
            Message::Open => self.modal = true,
            Message::Close => self.modal = false,
        }
    }

    fn observes_frame_input(&self) -> bool {
        self.observe
    }

    fn animation_frame_with_press_detail(
        &mut self,
        _: AnimationFrame<'_>,
        _: FrameInput<'_>,
        _: Option<&str>,
        press: Option<FramePress<'_>>,
        _: Option<&str>,
    ) -> InputAnimationUpdate {
        if let Some(press) = press {
            self.reports.push((press.phase, press.sequence));
        }
        InputAnimationUpdate::default()
    }

    fn view(&self) -> View<Message> {
        let row = self.shown.then(|| {
            let node = Node::new(self.role, "Row")
                .id(ROW)
                .disabled(self.disabled)
                .styled(
                    Style::column()
                        .width(Length::Px(self.size.0))
                        .height(Length::Px(self.size.1))
                        .corners(Corners::new(4., 16., 16., 4.))
                        .state_layer(INK),
                )
                .state_layer_alphas(20, 26, 26);
            let row = if self.passive_tab {
                View::new(
                    node.press_state_layer_ink(PRESS_INK)
                        .press_ripple_on_focusable(),
                )
            } else {
                let node = if self.distinct_press_ink {
                    node.press_state_layer_ink(PRESS_INK)
                } else {
                    node
                };
                let node = node.press_ripple(None);
                let node = if self.follows_width {
                    node.press_ripple_follows_face_width()
                } else {
                    node
                };
                View::new(node).on_press(Message::Activate)
            };
            if let Some(session) = &self.drag {
                row.on_point_drag_with_bounds(session.clone(), |_, _| None)
            } else {
                row
            }
        });
        let second = self.second_button.then(|| {
            View::new(
                Node::new(Role::Button, "Other")
                    .id("other")
                    .styled(
                        Style::column()
                            .width(Length::Px(120.))
                            .height(Length::Px(40.))
                            .state_layer(INK),
                    )
                    .state_layer_alphas(20, 26, 26)
                    .press_ripple(None),
            )
            .on_press(Message::Activate)
        });
        let scroll = View::new(
            Node::new(Role::Group, "Scroll").id("scroll").styled(
                Style::column()
                    .width(Length::Px(240.))
                    .height(Length::Px(80.))
                    .clip(true),
            ),
        )
        .children(row.into_iter().chain(second).chain([View::new(
            Node::new(Role::Group, "").styled(Style::column().height(Length::Px(240.))),
        )]));
        let scroll = if self.touch_pan {
            scroll.vertical_touch_scroll()
        } else {
            scroll
        };
        let modal = self.modal.then(|| {
            View::new(
                Node::new(Role::Dialog, "Dialog")
                    .id("modal")
                    .styled(Style::column().fixed(Insets::all(0.))),
            )
            .modal_overlay(Message::Close)
        });
        View::new(Node::new(Role::Window, "Ripple")).children(std::iter::once(scroll).chain(modal))
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}

fn draw(runtime: &mut Runtime<App>) -> ExtendedDisplayList {
    runtime.render_extended(320., 220., &mut Metrics).unwrap()
}

fn frame(runtime: &mut Runtime<App>, time: f64) -> ExtendedDisplayList {
    runtime.set_time(time);
    draw(runtime)
}

fn event(runtime: &mut Runtime<App>, event: Event) {
    runtime.dispatch(event).unwrap();
}

fn down(runtime: &mut Runtime<App>) {
    event(runtime, Event::PointerDown { x: 24., y: 28. });
}

fn up(runtime: &mut Runtime<App>) {
    event(runtime, Event::PointerUp { x: 24., y: 28. });
}

fn key_down(runtime: &mut Runtime<App>, key: Key, repeat: bool) {
    let press = KeyPress::new(key, Modifiers::default()).with_repeat(repeat);
    if !runtime.key(&press).unwrap() {
        event(runtime, Event::Activate);
    }
}

fn key_up(runtime: &mut Runtime<App>, key: Key) {
    runtime.key_released(&key);
}

fn row(runtime: &Runtime<App>) -> Rect {
    let id = runtime.dom().by_id(ROW).unwrap();
    runtime.computed().unwrap().nodes[id.index()].bounds
}

fn wave(frame: &ExtendedDisplayList) -> Option<&PathFill> {
    let mut paths = frame.ops().iter().filter_map(|op| match op {
        ExtendedPaintOp::FillPath(path) => Some(path),
        _ => None,
    });
    let wave = paths.next();
    assert!(paths.next().is_none(), "a pointer sequence has one wave");
    wave
}

fn steady_press(frame: &ExtendedDisplayList) -> bool {
    has_tint(frame, INK, 26)
}

fn has_tint(frame: &ExtendedDisplayList, ink: Color, alpha: u8) -> bool {
    frame.ops().iter().any(|op| {
        let color = match op {
            ExtendedPaintOp::Legacy(PaintOp::Quad { color, .. })
            | ExtendedPaintOp::Legacy(PaintOp::Shape { color, .. }) => color,
            _ => return false,
        };
        *color == Color(ink.0, ink.1, ink.2, alpha)
    })
}

#[test]
fn a_selected_tab_can_paint_a_distinct_press_without_an_action() {
    let mut runtime = Runtime::new(App {
        role: Role::Tab,
        passive_tab: true,
        ..App::default()
    })
    .unwrap();
    frame(&mut runtime, 0.);
    event(&mut runtime, Event::PointerMove { x: 24., y: 28. });
    assert!(has_tint(&frame(&mut runtime, 0.), INK, 20));

    down(&mut runtime);
    frame(&mut runtime, 1000.);
    let held = frame(&mut runtime, 1075.);
    let expected = Color(PRESS_INK.0, PRESS_INK.1, PRESS_INK.2, 26);
    assert_eq!(wave(&held).unwrap().color(), expected);
    assert!(!has_tint(&held, PRESS_INK, 26));
    assert!(!steady_press(&held));

    up(&mut runtime);
    assert_eq!(runtime.focused(), Some(ROW));
    assert!(!runtime.activate(ROW).unwrap());
    assert_eq!(runtime.app().taps, 0);

    runtime.set_reduced_motion(true);
    down(&mut runtime);
    let reduced = frame(&mut runtime, 1175.);
    assert!(wave(&reduced).is_none());
    assert!(has_tint(&reduced, PRESS_INK, 26));
    assert!(!steady_press(&reduced));
    up(&mut runtime);
    assert!(steady_press(&frame(&mut runtime, 1200.)));
    assert_eq!(runtime.app().taps, 0);
}

#[test]
fn held_press_starts_transparent_grows_to_cover_and_fades_after_release() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    frame(&mut runtime, 0.);
    let bounds = row(&runtime);
    down(&mut runtime);

    let first = frame(&mut runtime, 1000.);
    assert!(wave(&first).is_none());
    assert!(
        !steady_press(&first),
        "the held first sample must not flash across the row"
    );
    assert!(runtime.needs_frame());

    let growing = frame(&mut runtime, 1075.);
    let early = wave(&growing).unwrap();
    assert_eq!(early.color().3, 26);
    assert!(early.rect().contains(24., 28.));
    assert!(early.rect().width < bounds.width);
    assert!(!steady_press(&growing));

    let covered = frame(&mut runtime, 1225.);
    assert_eq!(wave(&covered).unwrap().rect(), bounds);
    assert!(!runtime.needs_frame());
    assert_eq!(runtime.app().taps, 0);

    up(&mut runtime);
    assert_eq!(wave(&frame(&mut runtime, 1225.)).unwrap().color().3, 26);
    assert_eq!(wave(&frame(&mut runtime, 1300.)).unwrap().color().3, 13);
    assert!(wave(&frame(&mut runtime, 1375.)).is_none());
    assert_eq!(runtime.app().taps, 1);
    assert_eq!(runtime.focused(), Some(ROW));
    assert_eq!(runtime.app().reports, []);
    assert!(!runtime.needs_frame());
}

#[test]
fn a_coalesced_touch_release_still_paints_and_does_not_leak_to_an_app_observer() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    frame(&mut runtime, 0.);
    runtime
        .dispatch_touch(Event::PointerDown { x: 225., y: 26. })
        .unwrap();
    runtime
        .dispatch_touch(Event::PointerUp { x: 225., y: 26. })
        .unwrap();
    runtime.apply(Message::Observe).unwrap();
    let started = frame(&mut runtime, 25.);
    let pulse = wave(&started).unwrap();
    assert!(pulse.rect().contains(225., 26.));
    assert!(!pulse.rect().contains(20., 26.));
    assert!(runtime.app().reports.is_empty());
    assert_eq!(runtime.app().taps, 1);

    // The next sequence is visible to the app, and its terminal is delivered once.
    down(&mut runtime);
    frame(&mut runtime, 25.);
    let [(FramePressPhase::Held, sequence)] = runtime.app().reports.as_slice() else {
        panic!("observer did not receive exactly one held record");
    };
    let sequence = *sequence;
    up(&mut runtime);
    assert!(wave(&frame(&mut runtime, 30.)).is_some());
    assert!(wave(&frame(&mut runtime, 45.)).is_some());
    assert_eq!(
        runtime.app().reports,
        [
            (FramePressPhase::Held, sequence),
            (FramePressPhase::Released, sequence)
        ]
    );
    assert_eq!(runtime.app().taps, 2);
}

#[test]
fn rejected_release_scope_replacement_and_geometry_changes_clear_the_wave() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    frame(&mut runtime, 0.);
    down(&mut runtime);
    frame(&mut runtime, 0.);
    assert!(wave(&frame(&mut runtime, 75.)).is_some());
    event(&mut runtime, Event::PointerUp { x: 280., y: 35. });
    assert!(wave(&frame(&mut runtime, 75.)).is_none());
    assert_eq!(runtime.app().taps, 0);

    down(&mut runtime);
    up(&mut runtime);
    runtime.apply(Message::Show(false)).unwrap();
    runtime.apply(Message::Show(true)).unwrap();
    assert!(wave(&frame(&mut runtime, 80.)).is_none());

    down(&mut runtime);
    up(&mut runtime);
    runtime.apply(Message::Role(Role::Checkbox)).unwrap();
    runtime.apply(Message::Role(Role::Button)).unwrap();
    assert!(wave(&frame(&mut runtime, 85.)).is_none());

    down(&mut runtime);
    up(&mut runtime);
    assert!(wave(&frame(&mut runtime, 90.)).is_some());
    runtime.apply(Message::Open).unwrap();
    runtime.apply(Message::Close).unwrap();
    assert!(wave(&frame(&mut runtime, 95.)).is_none());

    down(&mut runtime);
    up(&mut runtime);
    assert!(wave(&frame(&mut runtime, 100.)).is_some());
    assert!(runtime.pointer_geometry_changed().unwrap());
    assert!(wave(&frame(&mut runtime, 105.)).is_none());

    down(&mut runtime);
    up(&mut runtime);
    assert!(wave(&frame(&mut runtime, 110.)).is_some());
    event(&mut runtime, Event::Blur);
    assert!(wave(&frame(&mut runtime, 115.)).is_none());
    assert_eq!(runtime.app().taps, 5);
    assert!(!runtime.needs_frame());
}

#[test]
fn a_ripple_can_follow_face_width_without_following_height_changes() {
    for follows_width in [false, true] {
        let mut runtime = Runtime::new(App {
            size: (208., 60.),
            follows_width,
            ..App::default()
        })
        .unwrap();
        frame(&mut runtime, 0.);
        down(&mut runtime);
        frame(&mut runtime, 0.);
        assert!(wave(&frame(&mut runtime, 75.)).is_some());

        runtime.apply(Message::Size(240., 60.)).unwrap();
        assert_eq!(wave(&frame(&mut runtime, 90.)).is_some(), follows_width);
        runtime.apply(Message::Size(240., 68.)).unwrap();
        assert!(wave(&frame(&mut runtime, 105.)).is_none());
    }
}

#[test]
fn reduced_motion_and_no_clock_keep_the_steady_feedback_without_rearming() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    draw(&mut runtime);
    down(&mut runtime);
    let still = draw(&mut runtime);
    assert!(steady_press(&still));
    assert!(wave(&still).is_none());
    assert!(!runtime.needs_frame());
    let clock_started = frame(&mut runtime, 500.);
    assert!(steady_press(&clock_started));
    assert!(wave(&clock_started).is_none());
    up(&mut runtime);
    frame(&mut runtime, 500.);

    down(&mut runtime);
    frame(&mut runtime, 500.);
    assert!(wave(&frame(&mut runtime, 575.)).is_some());
    runtime.set_reduced_motion(true);
    let reduced = frame(&mut runtime, 575.);
    assert!(steady_press(&reduced));
    assert!(wave(&reduced).is_none());
    assert!(!runtime.needs_frame());
    runtime.set_reduced_motion(false);
    assert!(wave(&frame(&mut runtime, 600.)).is_none());
    up(&mut runtime);
    assert!(wave(&frame(&mut runtime, 600.)).is_none());
    assert_eq!(runtime.app().taps, 2);
}

#[test]
fn scroll_translates_the_local_wave_and_full_clip_retires_the_sequence() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    // Isolate press-ripple frame retirement at t = 100 ms from the 1.2 s Auto scrollbar hold/fade window.
    runtime.set_scrollbar_visibility(ScrollbarVisibility::Never);
    frame(&mut runtime, 0.);
    down(&mut runtime);
    frame(&mut runtime, 0.);
    let first = frame(&mut runtime, 75.);
    let start = wave(&first).unwrap();
    let bounds = row(&runtime);
    let scroll = |runtime: &mut Runtime<App>, delta_y| {
        event(
            runtime,
            Event::Scroll {
                x: 24.,
                y: 28.,
                delta_x: 0.,
                delta_y,
            },
        );
    };

    scroll(&mut runtime, 20.);
    let scrolled = frame(&mut runtime, 75.);
    let translated = wave(&scrolled).unwrap();
    assert_eq!(row(&runtime).y, bounds.y - 20.);
    assert_eq!(translated.rect().y, translated.clip().y);
    assert_eq!(
        translated.rect().y + translated.rect().height,
        start.rect().y + start.rect().height - 20.
    );
    assert_eq!(translated.clip(), Rect::new(0., 0., 240., 80.));

    scroll(&mut runtime, 80.);
    assert!(wave(&frame(&mut runtime, 100.)).is_none());
    assert!(!runtime.needs_frame());
    scroll(&mut runtime, -100.);
    assert!(wave(&frame(&mut runtime, 150.)).is_none());
    assert_eq!(runtime.app().taps, 0);
}

#[test]
fn a_drag_claim_cancels_the_stock_wave_and_its_activation() {
    let mut runtime = Runtime::new(App {
        drag: Some(PointDragSession::new()),
        ..App::default()
    })
    .unwrap();
    frame(&mut runtime, 0.);
    down(&mut runtime);
    frame(&mut runtime, 0.);
    assert!(wave(&frame(&mut runtime, 75.)).is_some());
    event(&mut runtime, Event::PointerMove { x: 70., y: 28. });
    assert!(wave(&frame(&mut runtime, 75.)).is_none());
    event(&mut runtime, Event::PointerUp { x: 70., y: 28. });
    assert!(wave(&frame(&mut runtime, 100.)).is_none());
    assert_eq!(runtime.app().taps, 0);
    assert!(!runtime.needs_frame());
}

#[test]
fn enter_and_space_start_center_ripple_and_fade_on_release() {
    for key in [Key::Enter, Key::Space] {
        let mut runtime = Runtime::new(App {
            distinct_press_ink: true,
            ..App::default()
        })
        .unwrap();
        frame(&mut runtime, 0.);
        event(&mut runtime, Event::FocusNext { reverse: false });
        assert_eq!(runtime.focused(), Some(ROW));
        let bounds = row(&runtime);
        let center = (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.);

        key_down(&mut runtime, key.clone(), false);
        // Enter activates on key down, Space on release (#448).
        let taps_while_held = usize::from(key == Key::Enter);
        assert_eq!(runtime.app().taps, taps_while_held, "{key:?}");

        let first = frame(&mut runtime, 1000.);
        assert!(wave(&first).is_none());
        assert!(
            !has_tint(&first, PRESS_INK, 26),
            "held first sample must not flash steady press for {key:?}"
        );
        assert!(runtime.needs_frame());

        let growing = frame(&mut runtime, 1075.);
        let early = wave(&growing).unwrap();
        assert_eq!(
            early.color(),
            Color(PRESS_INK.0, PRESS_INK.1, PRESS_INK.2, 26)
        );
        assert!(early.rect().contains(center.0, center.1));
        assert!(early.rect().width < bounds.width);
        let early_cx = early.rect().x + early.rect().width / 2.;
        let early_cy = early.rect().y + early.rect().height / 2.;
        assert!(
            (early_cx - center.0).abs() <= 1. && (early_cy - center.1).abs() <= 1.,
            "keyboard ripple must be centered at {center:?}, got ({early_cx}, {early_cy})"
        );
        assert!(!has_tint(&growing, PRESS_INK, 26));

        let covered = frame(&mut runtime, 1225.);
        assert_eq!(wave(&covered).unwrap().rect(), bounds);
        assert!(!runtime.needs_frame());

        // Key repeat while held must not start a new ripple.
        key_down(&mut runtime, key.clone(), true);
        let repeated = frame(&mut runtime, 1250.);
        assert_eq!(wave(&repeated).unwrap().rect(), bounds);
        assert_eq!(wave(&repeated).unwrap().color().3, 26);
        assert!(!runtime.needs_frame());

        key_up(&mut runtime, key.clone());
        assert_eq!(wave(&frame(&mut runtime, 1250.)).unwrap().color().3, 26);
        assert_eq!(wave(&frame(&mut runtime, 1325.)).unwrap().color().3, 13);
        assert!(wave(&frame(&mut runtime, 1400.)).is_none());
        assert!(!runtime.needs_frame());
        assert_eq!(runtime.app().reports, []);
    }
}

#[test]
fn disabled_control_shows_no_keyboard_ripple_and_press_only_sources_do_not_stick() {
    let mut disabled_rt = Runtime::new(App {
        distinct_press_ink: true,
        disabled: true,
        ..App::default()
    })
    .unwrap();
    frame(&mut disabled_rt, 0.);
    key_down(&mut disabled_rt, Key::Enter, false);
    let after = frame(&mut disabled_rt, 75.);
    assert!(wave(&after).is_none());
    assert!(!has_tint(&after, PRESS_INK, 26));
    assert!(!disabled_rt.needs_frame());
    assert_eq!(disabled_rt.app().taps, 0);

    // Press-only sources (bare Event::Activate and Runtime::activate) must not leave a stuck ripple or press.
    let mut runtime = Runtime::new(App {
        distinct_press_ink: true,
        ..App::default()
    })
    .unwrap();
    frame(&mut runtime, 0.);
    event(&mut runtime, Event::FocusNext { reverse: false });
    event(&mut runtime, Event::Activate);
    assert_eq!(runtime.app().taps, 1);
    let after_activate = frame(&mut runtime, 75.);
    assert!(wave(&after_activate).is_none());
    assert!(!has_tint(&after_activate, PRESS_INK, 26));
    assert!(!runtime.needs_frame());

    assert!(runtime.activate(ROW).unwrap());
    assert_eq!(runtime.app().taps, 2);
    let after_direct = frame(&mut runtime, 150.);
    assert!(wave(&after_direct).is_none());
    assert!(!has_tint(&after_direct, PRESS_INK, 26));
    assert!(!runtime.needs_frame());
}

#[test]
fn keyboard_ripple_clears_when_release_never_comes() {
    // 1. Blur
    let mut runtime = Runtime::new(App {
        distinct_press_ink: true,
        second_button: true,
        ..App::default()
    })
    .unwrap();
    frame(&mut runtime, 0.);
    event(&mut runtime, Event::FocusNext { reverse: false });
    key_down(&mut runtime, Key::Enter, false);
    frame(&mut runtime, 0.);
    assert!(wave(&frame(&mut runtime, 75.)).is_some());
    event(&mut runtime, Event::Blur);
    let blurred = frame(&mut runtime, 100.);
    assert!(wave(&blurred).is_none());
    assert!(!has_tint(&blurred, PRESS_INK, 26));
    assert!(!runtime.needs_frame());

    // 2. Focus change (Tab) clears both held and fading keyboard ripples
    event(&mut runtime, Event::FocusNext { reverse: false });
    assert_eq!(runtime.focused(), Some(ROW));
    key_down(&mut runtime, Key::Space, false);
    frame(&mut runtime, 100.);
    assert!(wave(&frame(&mut runtime, 175.)).is_some());
    event(&mut runtime, Event::FocusNext { reverse: false });
    assert_eq!(runtime.focused(), Some("other"));
    let moved = frame(&mut runtime, 200.);
    assert!(wave(&moved).is_none());
    assert!(!has_tint(&moved, PRESS_INK, 26));
    assert!(!runtime.needs_frame());

    event(&mut runtime, Event::FocusNext { reverse: true });
    assert_eq!(runtime.focused(), Some(ROW));
    key_down(&mut runtime, Key::Enter, false);
    key_up(&mut runtime, Key::Enter);
    assert!(wave(&frame(&mut runtime, 200.)).is_some());
    event(&mut runtime, Event::FocusNext { reverse: false });
    assert_eq!(runtime.focused(), Some("other"));
    let moved_fading = frame(&mut runtime, 210.);
    assert!(wave(&moved_fading).is_none());
    assert!(!has_tint(&moved_fading, PRESS_INK, 26));
    assert!(!runtime.needs_frame());

    // 3. Modal open/close
    event(&mut runtime, Event::FocusNext { reverse: true });
    assert_eq!(runtime.focused(), Some(ROW));
    key_down(&mut runtime, Key::Enter, false);
    frame(&mut runtime, 200.);
    assert!(wave(&frame(&mut runtime, 275.)).is_some());
    runtime.apply(Message::Open).unwrap();
    runtime.apply(Message::Close).unwrap();
    let after_modal = frame(&mut runtime, 300.);
    assert!(wave(&after_modal).is_none());
    assert!(!has_tint(&after_modal, PRESS_INK, 26));
    assert!(!runtime.needs_frame());

    // 4. Control removed
    key_down(&mut runtime, Key::Space, false);
    frame(&mut runtime, 300.);
    assert!(wave(&frame(&mut runtime, 375.)).is_some());
    runtime.apply(Message::Show(false)).unwrap();
    runtime.apply(Message::Show(true)).unwrap();
    let after_remove = frame(&mut runtime, 400.);
    assert!(wave(&after_remove).is_none());
    assert!(!has_tint(&after_remove, PRESS_INK, 26));
    assert!(!runtime.needs_frame());

    // 5. Role changed
    event(&mut runtime, Event::FocusNext { reverse: false });
    assert_eq!(runtime.focused(), Some(ROW));
    key_down(&mut runtime, Key::Enter, false);
    frame(&mut runtime, 400.);
    assert!(wave(&frame(&mut runtime, 475.)).is_some());
    runtime.apply(Message::Role(Role::Checkbox)).unwrap();
    runtime.apply(Message::Role(Role::Button)).unwrap();
    let after_role = frame(&mut runtime, 500.);
    assert!(wave(&after_role).is_none());
    assert!(!has_tint(&after_role, PRESS_INK, 26));
    assert!(!runtime.needs_frame());
}

#[test]
fn keyboard_reduced_motion_and_no_clock_keep_clean_static_feedback() {
    let mut runtime = Runtime::new(App {
        distinct_press_ink: true,
        ..App::default()
    })
    .unwrap();
    draw(&mut runtime);
    event(&mut runtime, Event::FocusNext { reverse: false });
    key_down(&mut runtime, Key::Enter, false);
    let still = draw(&mut runtime);
    assert!(has_tint(&still, PRESS_INK, 26));
    assert!(wave(&still).is_none());
    assert!(!runtime.needs_frame());
    let clock_started = frame(&mut runtime, 500.);
    assert!(has_tint(&clock_started, PRESS_INK, 26));
    assert!(wave(&clock_started).is_none());
    key_up(&mut runtime, Key::Enter);
    let released = frame(&mut runtime, 500.);
    assert!(!has_tint(&released, PRESS_INK, 26));
    assert!(wave(&released).is_none());

    key_down(&mut runtime, Key::Space, false);
    frame(&mut runtime, 500.);
    assert!(wave(&frame(&mut runtime, 575.)).is_some());
    runtime.set_reduced_motion(true);
    let reduced = frame(&mut runtime, 575.);
    assert!(has_tint(&reduced, PRESS_INK, 26));
    assert!(wave(&reduced).is_none());
    assert!(!runtime.needs_frame());
    key_up(&mut runtime, Key::Space);
    let released_reduced = frame(&mut runtime, 600.);
    assert!(!has_tint(&released_reduced, PRESS_INK, 26));
    assert!(wave(&released_reduced).is_none());
    assert!(!runtime.needs_frame());
}

#[test]
fn fast_repeated_pointer_and_keyboard_presses_settle_cleanly() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    frame(&mut runtime, 0.);

    // Fast repeated pointer presses before earlier fade completes.
    for step in 0..3 {
        let base = step as f64 * 40.;
        down(&mut runtime);
        frame(&mut runtime, base);
        up(&mut runtime);
        assert!(wave(&frame(&mut runtime, base + 20.)).is_some());
    }
    assert_eq!(runtime.app().taps, 3);
    assert!(wave(&frame(&mut runtime, 80. + 225. + 150.)).is_none());
    assert!(!runtime.needs_frame());

    // Fast repeated keyboard presses (alternating Enter and Space).
    assert_eq!(runtime.focused(), Some(ROW));
    for (step, key) in [Key::Enter, Key::Space, Key::Enter].into_iter().enumerate() {
        let base = 500. + step as f64 * 40.;
        key_down(&mut runtime, key.clone(), false);
        frame(&mut runtime, base);
        key_up(&mut runtime, key);
        assert!(wave(&frame(&mut runtime, base + 20.)).is_some());
    }
    assert_eq!(runtime.app().taps, 6);
    assert!(wave(&frame(&mut runtime, 580. + 225. + 150.)).is_none());
    assert!(!runtime.needs_frame());
}

fn touch(runtime: &mut Runtime<App>, event: Event) {
    runtime.dispatch_touch(event).unwrap();
}

fn touch_down(runtime: &mut Runtime<App>) {
    touch(runtime, Event::PointerDown { x: 24., y: 28. });
}

fn touch_up(runtime: &mut Runtime<App>) {
    touch(runtime, Event::PointerUp { x: 24., y: 28. });
}

#[test]
fn a_held_touch_waits_before_the_ripple_and_a_mouse_does_not() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    frame(&mut runtime, 0.);
    let bounds = row(&runtime);
    touch_down(&mut runtime);
    for time in [1000., 1075., 1149.] {
        let waiting = frame(&mut runtime, time);
        assert!(wave(&waiting).is_none(), "no wave at {time}");
        assert!(!steady_press(&waiting), "no press tint at {time}");
        assert!(runtime.needs_frame());
    }
    assert!(wave(&frame(&mut runtime, 1150.)).is_none());
    let growing = frame(&mut runtime, 1225.);
    let early = wave(&growing).unwrap();
    assert_eq!(early.color().3, 26);
    assert!(early.rect().width < bounds.width);
    assert_eq!(wave(&frame(&mut runtime, 1375.)).unwrap().rect(), bounds);
    touch_up(&mut runtime);
    frame(&mut runtime, 1400.);
    assert!(wave(&frame(&mut runtime, 1600.)).is_none());
    assert_eq!(runtime.app().taps, 1);

    down(&mut runtime);
    frame(&mut runtime, 2000.);
    assert!(wave(&frame(&mut runtime, 2075.)).is_some());
}

#[test]
fn a_touch_scroll_inside_the_delay_shows_no_ripple() {
    let mut runtime = Runtime::new(App {
        touch_pan: true,
        ..App::default()
    })
    .unwrap();
    runtime.set_scrollbar_visibility(ScrollbarVisibility::Never);
    frame(&mut runtime, 0.);
    let before = row(&runtime);
    touch_down(&mut runtime);
    assert!(wave(&frame(&mut runtime, 1000.)).is_none());
    runtime.set_time(1100.);
    touch(&mut runtime, Event::PointerMove { x: 24., y: -2. });
    for time in [1100., 1150., 1225., 1400.] {
        let scrolled = frame(&mut runtime, time);
        assert!(wave(&scrolled).is_none(), "no wave at {time}");
        assert!(!steady_press(&scrolled), "no press tint at {time}");
    }
    assert!(row(&runtime).y < before.y, "the contact scrolled");
    touch(&mut runtime, Event::PointerUp { x: 24., y: -2. });
    assert!(wave(&frame(&mut runtime, 1500.)).is_none());
    assert_eq!(runtime.app().taps, 0);
}

#[test]
fn a_touch_tap_shorter_than_the_delay_starts_its_ripple_at_release() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    frame(&mut runtime, 0.);
    touch_down(&mut runtime);
    assert!(wave(&frame(&mut runtime, 1000.)).is_none());
    runtime.set_time(1050.);
    touch_up(&mut runtime);
    let released = draw(&mut runtime);
    assert_eq!(
        wave(&released).unwrap().color().3,
        26,
        "a release shows at once, as for a coalesced tap"
    );
    assert_eq!(wave(&frame(&mut runtime, 1125.)).unwrap().color().3, 26);
    assert!(wave(&frame(&mut runtime, 1500.)).is_none());
    assert_eq!(runtime.app().taps, 1);
    assert!(!runtime.needs_frame());
}

#[test]
fn reduced_motion_touch_keeps_the_static_feedback_from_the_first_frame() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.set_reduced_motion(true);
    frame(&mut runtime, 0.);
    touch_down(&mut runtime);
    let held = frame(&mut runtime, 1000.);
    assert!(steady_press(&held));
    assert!(wave(&held).is_none());
    assert!(!runtime.needs_frame());
}
