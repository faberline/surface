use surface::{Color, ExtendedPaintOp, Node, PaintOp, Rect, TextMeasurer};
use surface_app::{
    AccessibilityAdjustment, AccessibilityAdjustmentResult, AccessibilityFocusResult,
    AnimationFrame, Application, EditKey, Event, FrameInput, InputAnimationUpdate, Key, KeyPress,
    Modifiers, Runtime, SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, time_scroll_layout, ClockFormat, Theme, TimeField, TimeInputEffect,
    TimeInputLabels, TimeInputLocale, TimeInputOptions, TimeInputPresentation, TimeInputSession,
    TimeOfDay, TimeScrollEvent, TimeScrollLabels, TimeScrollMode, TimeScrollOptions,
    TimeScrollState,
};

const PICKER: &str = "picker";
const HOUR: &str = "picker-hour-wheel";
const MINUTE: &str = "picker-minute-wheel";
const OPEN: &str = "open";
const INPUT_LABELS: TimeInputLabels<'static> = TimeInputLabels {
    hour: "小時",
    minute: "分鐘",
    period: "時段",
    hour_hint: "輸入小時",
    minute_hint: "輸入分鐘",
    confirm: "儲存",
    cancel: "取消",
    error_text: &|_, _, _| "無效的時間".into(),
};
const SCROLL_LABELS: TimeScrollLabels<'static> = TimeScrollLabels {
    use_input: "文字輸入",
    use_scroll: "捲動輸入",
    unfit: "空間不足",
    unset: "未設定",
};

fn time(hour: u8, minute: u8) -> TimeOfDay {
    TimeOfDay::new(hour, minute).unwrap()
}

fn locale() -> TimeInputLocale<'static> {
    TimeInputLocale::new("上午", "下午", ":")
}

#[derive(Clone)]
enum Message {
    Open,
    Picker(TimeScrollEvent),
}

struct App {
    state: Option<TimeScrollState>,
    viewport: Rect,
    scale: f32,
    clock: ClockFormat,
    presentation: TimeInputPresentation,
    disabled: bool,
    forced: bool,
    coincident: bool,
    saved: TimeOfDay,
    commits: usize,
}

impl App {
    fn new(presentation: TimeInputPresentation, clock: ClockFormat, scale: f32) -> Self {
        let mut app = Self {
            state: None,
            viewport: Rect::new(0., 0., 840., 720.),
            scale,
            clock,
            presentation,
            disabled: false,
            forced: false,
            coincident: false,
            saved: time(9, 7),
            commits: 0,
        };
        if presentation == TimeInputPresentation::Inline {
            app.open();
        }
        app
    }

    fn picker_viewport(&self) -> Rect {
        let mut viewport = self.viewport;
        if self.presentation == TimeInputPresentation::Inline {
            // Theme::page reserves 28 dp on both sides of the inline content.
            viewport.width = (viewport.width - 56.).max(0.);
        }
        viewport
    }

    fn fits(&self) -> bool {
        time_scroll_layout(
            self.picker_viewport().width,
            self.viewport.height,
            self.scale,
            self.clock,
            self.presentation,
        )
        .is_some()
    }

    fn open(&mut self) {
        let draft = TimeInputSession::new(Some(self.saved), self.clock, locale());
        self.state = Some(TimeScrollState::new(
            draft,
            TimeScrollMode::Scroll,
            self.fits(),
        ));
    }
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        let Message::Picker(event) = message else {
            self.open();
            return;
        };
        let Some(state) = self.state.as_mut() else {
            return;
        };
        match state.apply(event, false) {
            TimeInputEffect::Commit(value) => {
                self.saved = value;
                self.commits += 1;
                if self.presentation == TimeInputPresentation::Modal {
                    self.state = None;
                }
            }
            TimeInputEffect::Dismiss => self.state = None,
            TimeInputEffect::None => {}
        }
    }

    fn viewport_changed(&mut self, width: f32, height: f32) -> bool {
        let viewport = Rect::new(0., 0., width, height);
        if self.viewport == viewport {
            return false;
        }
        self.viewport = viewport;
        let fits = self.fits();
        if let Some(state) = self.state.as_mut() {
            state.apply(TimeScrollEvent::SetScrollFits(fits), true);
        }
        true
    }

    fn text_scale(&self) -> f32 {
        self.scale
    }

    fn animation_frame_with_input(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
    ) -> InputAnimationUpdate {
        let Some(state) = self.state.as_mut() else {
            return InputAnimationUpdate::default();
        };
        let field = match input.focused {
            Some(HOUR | "picker-hour-input") => Some(TimeField::Hour),
            Some(MINUTE | "picker-minute-input") => Some(TimeField::Minute),
            _ => None,
        };
        let focus_change = match state.mode() {
            TimeScrollMode::Scroll => state.observe_scroll_focus(field),
            TimeScrollMode::Input => state.observe_input_focus(field),
        };
        let mut animation = state.advance(frame.now_ms, frame.reduced_motion);
        animation.rebuild |= focus_change;
        InputAnimationUpdate {
            animation,
            suppress_touch_activation: false,
        }
    }

    fn view(&self) -> View<Message> {
        let theme = Theme::dark();
        let picker = self.state.as_ref().map(|state| {
            let options = TimeScrollOptions {
                input: TimeInputOptions {
                    id: PICKER,
                    title: "選擇時間",
                    labels: &INPUT_LABELS,
                    locale: locale(),
                    direction: LayoutDirection::RightToLeft,
                    presentation: self.presentation,
                    viewport: self.picker_viewport(),
                    disabled: self.disabled,
                    restore_focus_to: Some(OPEN),
                },
                labels: &SCROLL_LABELS,
                text_scale: self.scale,
            };
            if self.forced {
                let mut colors = system_colors();
                if self.coincident {
                    colors.highlight = colors.canvas;
                }
                theme.time_scroll_with_system_colors(options, state, Message::Picker, colors)
            } else {
                theme.time_scroll(options, state, Message::Picker)
            }
        });
        theme.page(std::iter::once(theme.button(OPEN, "開啟", Message::Open)).chain(picker))
    }
}

fn system_colors() -> SystemContrastColors {
    SystemContrastColors::new(
        SystemColorPair {
            background: Color(1, 2, 3, 255),
            foreground: Color(240, 241, 242, 255),
        },
        SystemColorPair {
            background: Color(10, 11, 12, 255),
            foreground: Color(220, 221, 222, 255),
        },
        SystemColorPair {
            background: Color(40, 41, 42, 255),
            foreground: Color(250, 251, 252, 255),
        },
    )
    .with_disabled_text(Color(70, 71, 72, 255))
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let limit = width.unwrap_or(f32::INFINITY);
        let mut line_width: f32 = 0.;
        let mut longest: f32 = 0.;
        let mut lines = 1;
        for ch in text.chars() {
            let advance = if ch.is_ascii() { size * 0.58 } else { size };
            if line_width > 0. && line_width + advance > limit {
                longest = longest.max(line_width);
                line_width = 0.;
                lines += 1;
            }
            line_width += advance;
        }
        (longest.max(line_width), lines as f32 * size * 1.5)
    }
}

fn draw(runtime: &mut Runtime<App>) {
    let viewport = runtime.app().viewport;
    runtime
        .render(viewport.width, viewport.height, &mut Metrics)
        .unwrap();
}

fn start(app: App) -> Runtime<App> {
    let mut runtime = Runtime::new(app).unwrap();
    runtime.set_reduced_motion(true);
    draw(&mut runtime);
    runtime
}

fn open(runtime: &mut Runtime<App>) {
    runtime.activate(OPEN).unwrap();
    draw(runtime);
}

fn state(runtime: &Runtime<App>) -> &TimeScrollState {
    runtime.app().state.as_ref().unwrap()
}

fn node<'a>(runtime: &'a Runtime<App>, id: &str) -> &'a Node {
    runtime.dom().get(runtime.dom().by_id(id).unwrap()).unwrap()
}

fn visible_rect(runtime: &Runtime<App>, id: &str) -> Rect {
    let id = runtime.dom().by_id(id).unwrap();
    let computed = runtime.computed().unwrap();
    let node = &computed.nodes[id.index()];
    assert!(node.bounds.width > 0. && node.bounds.height > 0.);
    assert_eq!(node.bounds, node.clip.intersect(node.bounds));
    assert_eq!(node.bounds, computed.viewport.intersect(node.bounds));
    node.bounds
}

fn projected_focus(runtime: &mut Runtime<App>, id: &str) {
    let node = runtime.dom().by_id(id).unwrap();
    let target = runtime
        .accessibility_frame()
        .unwrap()
        .focus_target(node)
        .unwrap();
    let result = runtime.accessibility_focus(&target).unwrap();
    assert!(matches!(
        result,
        AccessibilityFocusResult::Moved | AccessibilityFocusResult::Unchanged
    ));
    draw(runtime);
    assert_eq!(runtime.focused(), Some(id));
}

fn projected_key(runtime: &mut Runtime<App>, source: &str, key: Key, fallback: Event) {
    let source = runtime.dom().by_id(source).unwrap();
    let target = runtime
        .accessibility_frame()
        .unwrap()
        .focus_target(source)
        .unwrap();
    let press = KeyPress::new(key, Modifiers::default());
    assert!(runtime
        .accessibility_key(&target, &press, fallback)
        .unwrap());
    draw(runtime);
}

fn edit(key: EditKey) -> Event {
    Event::Edit {
        key,
        extend: false,
        by_word: false,
    }
}

#[test]
fn inline_wheels_have_three_target_rows_and_one_adjustable_owner_each() {
    let mut runtime = start(App::new(
        TimeInputPresentation::Inline,
        ClockFormat::TwentyFourHour,
        1.,
    ));
    assert_eq!(runtime.accessibility_frame().unwrap().modal_root(), None);
    for id in [HOUR, MINUTE] {
        assert_eq!(visible_rect(&runtime, id).height, 48. + 52. + 48.);
    }
    assert!(visible_rect(&runtime, HOUR).x > visible_rect(&runtime, MINUTE).x);
    assert!(runtime.dom().by_id("picker-period").is_none());

    projected_focus(&mut runtime, HOUR);
    assert_eq!(
        node(&runtime, HOUR)
            .accessibility_adjustable()
            .unwrap()
            .value,
        Some(9.)
    );
    projected_key(&mut runtime, HOUR, Key::ArrowLeft, edit(EditKey::Left));
    assert_eq!(runtime.focused(), Some(MINUTE));
    assert_eq!(state(&runtime).active_field(), TimeField::Minute);
    projected_key(&mut runtime, MINUTE, Key::ArrowDown, edit(EditKey::Down));
    let id = runtime.dom().by_id(MINUTE).unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(frame.children(id).count(), 0);
    assert_eq!(
        frame
            .node(id)
            .unwrap()
            .node
            .accessibility_adjustable()
            .unwrap()
            .value,
        Some(8.)
    );
    let target = frame.adjustment_target(id).unwrap();
    assert_eq!(
        runtime
            .accessibility_adjust(&target, AccessibilityAdjustment::SetValue(59.))
            .unwrap(),
        AccessibilityAdjustmentResult::Adjusted,
    );
    assert_eq!(
        state(&runtime).input().validation().candidate(),
        Some(time(9, 59))
    );
    assert_eq!(runtime.focused(), Some(MINUTE));
    assert_eq!(runtime.app().commits, 0);
}

#[test]
fn inline_period_and_keyboard_share_a_column_next_to_the_wheels() {
    let runtime = start(App::new(
        TimeInputPresentation::Inline,
        ClockFormat::TwelveHour,
        1.,
    ));
    let hour = visible_rect(&runtime, HOUR);
    let am = visible_rect(&runtime, "picker-am");
    let pm = visible_rect(&runtime, "picker-pm");
    let keyboard = visible_rect(&runtime, "picker-use-input");
    assert!(am.x + am.width <= hour.x);
    assert!(am.y + am.height <= pm.y && pm.y + pm.height <= keyboard.y);
    assert_eq!(am.x + am.width / 2., keyboard.x + keyboard.width / 2.);
    assert!(keyboard.width >= 48. && keyboard.height >= 48.);
}

#[test]
fn disabled_inline_wheels_offer_no_focus_or_adjustment() {
    let mut app = App::new(
        TimeInputPresentation::Inline,
        ClockFormat::TwentyFourHour,
        1.,
    );
    app.disabled = true;
    let runtime = start(app);
    let frame = runtime.accessibility_frame().unwrap();
    for key in [HOUR, MINUTE] {
        let id = runtime.dom().by_id(key).unwrap();
        assert!(frame.node(id).unwrap().node.is_disabled());
        assert!(frame.focus_target(id).is_none());
        assert!(frame.adjustment_target(id).is_none());
    }
    assert!(runtime.dom().by_id("picker-period").is_none());
}

#[test]
fn modal_enter_commits_once_and_escape_dismisses_new_draft() {
    let mut runtime = start(App::new(
        TimeInputPresentation::Modal,
        ClockFormat::TwelveHour,
        1.,
    ));
    open(&mut runtime);
    assert_eq!(runtime.focused(), Some(HOUR));
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(frame.modal_root(), runtime.dom().by_id(PICKER));
    assert!(frame.node(runtime.dom().by_id(OPEN).unwrap()).is_none());
    projected_key(&mut runtime, HOUR, Key::ArrowDown, edit(EditKey::Down));
    projected_key(&mut runtime, HOUR, Key::Enter, Event::Activate);
    assert!(runtime.app().state.is_none());
    assert_eq!(runtime.focused(), Some(OPEN));
    assert_eq!(
        (runtime.app().saved, runtime.app().commits),
        (time(10, 7), 1)
    );

    open(&mut runtime);
    projected_focus(&mut runtime, MINUTE);
    projected_key(&mut runtime, MINUTE, Key::ArrowDown, edit(EditKey::Down));
    assert_eq!(
        state(&runtime).input().validation().candidate(),
        Some(time(10, 8))
    );
    projected_key(&mut runtime, MINUTE, Key::Escape, Event::Cancel);
    assert!(runtime.app().state.is_none());
    assert_eq!(runtime.focused(), Some(OPEN));
    assert_eq!(
        (runtime.app().saved, runtime.app().commits),
        (time(10, 7), 1)
    );
}

#[test]
fn compact_fallback_and_explicit_return_preserve_the_exact_focused_field() {
    for (wheel, input) in [(HOUR, "picker-hour-input"), (MINUTE, "picker-minute-input")] {
        let mut runtime = start(App::new(
            TimeInputPresentation::Modal,
            ClockFormat::TwelveHour,
            2.,
        ));
        open(&mut runtime);
        projected_focus(&mut runtime, wheel);
        runtime.render(320., 240., &mut Metrics).unwrap();
        assert_eq!(state(&runtime).mode(), TimeScrollMode::Input);
        assert_eq!(runtime.focused(), Some(input));
        assert!(runtime.dom().by_id(wheel).is_none());
        assert!(node(&runtime, "picker-use-scroll").is_disabled());

        runtime.render(840., 720., &mut Metrics).unwrap();
        assert_eq!(state(&runtime).mode(), TimeScrollMode::Input);
        assert_eq!(runtime.focused(), Some(input));
        runtime.activate("picker-use-scroll").unwrap();
        draw(&mut runtime);
        assert_eq!(state(&runtime).mode(), TimeScrollMode::Scroll);
        assert_eq!(runtime.focused(), Some(wheel));
        assert_eq!(
            state(&runtime).input().validation().candidate(),
            Some(time(9, 7))
        );
        assert_eq!(runtime.app().commits, 0);
    }
}

#[test]
fn physical_neighbor_tap_and_release_only_drag_accept_one_value_each() {
    let mut runtime = start(App::new(
        TimeInputPresentation::Inline,
        ClockFormat::TwentyFourHour,
        1.,
    ));
    let wheel = visible_rect(&runtime, MINUTE);
    let (x, y) = (wheel.x + wheel.width / 2., wheel.y + wheel.height / 6.);

    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    draw(&mut runtime);
    assert_eq!(
        state(&runtime).input().validation().candidate(),
        Some(time(9, 6))
    );

    let middle = wheel.y + wheel.height / 2.;
    runtime
        .dispatch(Event::PointerDown { x, y: middle })
        .unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    draw(&mut runtime);
    assert_eq!(
        state(&runtime).input().validation().candidate(),
        Some(time(9, 7))
    );
    assert_eq!(state(&runtime).column(TimeField::Minute).preview, None);
    assert_eq!(runtime.app().commits, 0);
}

#[test]
fn taps_follow_the_painted_edges_while_the_minute_wheel_moves_in_either_direction() {
    for delta in [-15., -12.5, 0., 12.5] {
        for (bottom, inset, expected) in [
            (false, -0.25, 6),
            (false, 0., 7),
            (false, 0.25, 7),
            (true, -0.75, 7),
            (true, 0., 8),
            (true, 0.25, 8),
        ] {
            let mut runtime = start(App::new(
                TimeInputPresentation::Inline,
                ClockFormat::TwentyFourHour,
                1.,
            ));
            runtime.set_time(100.);
            draw(&mut runtime);
            let wheel = visible_rect(&runtime, MINUTE);
            let x = wheel.x + wheel.width / 2.;
            runtime
                .dispatch(Event::Scroll {
                    x,
                    y: wheel.y + wheel.height / 2.,
                    delta_x: 0.,
                    delta_y: delta,
                })
                .unwrap();
            draw(&mut runtime);
            assert_eq!(
                state(&runtime).column(TimeField::Minute).offset,
                7. + delta / 50.
            );
            let layout = runtime.computed().unwrap();
            let row = runtime
                .dom()
                .iter()
                .filter(|(_, node)| node.text_value() == Some("07"))
                .filter_map(|(_, node)| node.parent())
                .map(|id| layout.nodes[id.index()].bounds)
                .find(|bounds| bounds.x == wheel.x && bounds.height == 52.)
                .expect("painted 07 row in the Minute wheel");
            let y = row.y + if bottom { row.height } else { 0. } + inset;
            runtime.dispatch(Event::PointerDown { x, y }).unwrap();
            runtime.dispatch(Event::PointerUp { x, y }).unwrap();
            draw(&mut runtime);
            assert_eq!(
                state(&runtime).input().validation().candidate(),
                Some(time(9, expected)),
                "wheel delta {delta}, bottom {bottom}, inset {inset}"
            );
            assert_eq!(runtime.app().commits, 0);
        }
    }
}

#[test]
fn consecutive_taps_keep_blank_rows_and_an_unset_center_empty() {
    for (initial, taps) in [
        (None, [(24., None), (74., None), (100., Some(1))]),
        (Some(0), [(24., Some(0)), (100., Some(1)), (24., Some(0))]),
        (
            Some(59),
            [(124., Some(59)), (24., Some(58)), (100., Some(59))],
        ),
    ] {
        let mut app = App::new(
            TimeInputPresentation::Inline,
            ClockFormat::TwentyFourHour,
            1.,
        );
        let draft = TimeInputSession::new(initial.map(|m| time(9, m)), app.clock, locale());
        app.state = Some(TimeScrollState::new(draft, TimeScrollMode::Scroll, true));
        let mut runtime = start(app);
        let wheel = visible_rect(&runtime, MINUTE);
        let x = wheel.x + wheel.width / 2.;
        for (local_y, expected) in taps {
            let y = wheel.y + local_y;
            runtime.dispatch(Event::PointerDown { x, y }).unwrap();
            runtime.dispatch(Event::PointerUp { x, y }).unwrap();
            draw(&mut runtime);
            assert_eq!(state(&runtime).column(TimeField::Minute).selected, expected);
        }
        assert_eq!(runtime.app().commits, 0);
    }
}

#[test]
fn roomy_two_hundred_percent_layout_keeps_whole_wheels_and_actions_visible() {
    assert!(time_scroll_layout(
        320.,
        240.,
        2.,
        ClockFormat::TwelveHour,
        TimeInputPresentation::Modal
    )
    .is_none());
    for presentation in [TimeInputPresentation::Inline, TimeInputPresentation::Modal] {
        let mut runtime = start(App::new(presentation, ClockFormat::TwelveHour, 2.));
        if presentation == TimeInputPresentation::Modal {
            open(&mut runtime);
            for id in ["picker-cancel", "picker-confirm"] {
                let action = visible_rect(&runtime, id);
                assert!(action.height >= 48. && action.width >= 48.);
            }
        }
        for id in [HOUR, MINUTE] {
            let wheel = visible_rect(&runtime, id);
            assert!(wheel.height >= 3. * 48. && wheel.width >= 48.);
        }
        for id in ["picker-am", "picker-pm", "picker-use-input"] {
            let action = visible_rect(&runtime, id);
            assert!(action.height >= 48. && action.width >= 48.);
        }
        assert_eq!(node(&runtime, PICKER).name(), "選擇時間");
        assert!(runtime.dom().by_id("picker-title").is_none());
        runtime.activate("picker-use-input").unwrap();
        draw(&mut runtime);
        assert_eq!(runtime.focused(), Some("picker-hour-input"));
        if presentation == TimeInputPresentation::Inline {
            let hour = visible_rect(&runtime, "picker-hour-input");
            let pm = visible_rect(&runtime, "picker-pm");
            let toggle = visible_rect(&runtime, "picker-use-scroll");
            assert!(pm.x + pm.width <= hour.x);
            assert!(toggle.y >= pm.y + pm.height);
            assert_eq!(pm.x + pm.width / 2., toggle.x + toggle.width / 2.);
        }
        assert_eq!(node(&runtime, PICKER).name(), "選擇時間");
        assert!(runtime.dom().by_id("picker-title").is_none());
    }
}

#[test]
fn system_scroll_keeps_lane_and_adjustable_selection() {
    for clock in [ClockFormat::TwelveHour, ClockFormat::TwentyFourHour] {
        let mut example = App::new(TimeInputPresentation::Inline, clock, 1.);
        example.forced = true;
        let runtime = start(example);
        let dom = runtime.dom();
        let get = |id| dom.get(dom.by_id(id).unwrap()).unwrap();
        let c = system_colors();
        assert_eq!(get(HOUR).style().background, c.canvas.background);
        assert_eq!(
            get("picker-hour-wheel-lane").style().background,
            c.highlight.background
        );
        assert_eq!(
            get("picker-minute-wheel-lane").style().background,
            c.highlight.background
        );
        assert_eq!(get(HOUR).style().border_color, c.canvas.foreground);
        if clock == ClockFormat::TwentyFourHour {
            assert!(dom.by_id("picker-am").is_none());
        } else {
            assert_eq!(get("picker-am").is_checked(), Some(true));
        }
    }
    let mut example = App::new(
        TimeInputPresentation::Inline,
        ClockFormat::TwentyFourHour,
        1.,
    );
    example.forced = true;
    example.coincident = true;
    let mut runtime = start(example);
    let lane = runtime
        .dom()
        .get(runtime.dom().by_id("picker-hour-wheel-lane").unwrap())
        .unwrap();
    assert_eq!(lane.style().border_width, 3.);
    assert_eq!(lane.style().border_color, system_colors().canvas.foreground);
    let id = runtime.dom().by_id("picker-hour-wheel-lane").unwrap();
    let bounds = runtime.computed().unwrap().nodes[id.index()].bounds;
    let frame = runtime.render_extended(840., 720., &mut Metrics).unwrap();
    assert!(frame.ops().iter().any(|op| matches!(op,
        ExtendedPaintOp::Legacy(PaintOp::Stroke { rect, width, color, .. })
        if *rect == bounds && *width == 3. && *color == system_colors().canvas.foreground)));
    let wheel = visible_rect(&runtime, MINUTE);
    let x = wheel.x + wheel.width / 2.;
    let middle = wheel.y + wheel.height / 2.;
    runtime
        .dispatch(Event::PointerDown { x, y: middle })
        .unwrap();
    runtime
        .dispatch(Event::PointerMove {
            x,
            y: middle - wheel.height / 3.,
        })
        .unwrap();
    draw(&mut runtime);
    assert_eq!(
        state(&runtime).input().validation().candidate(),
        Some(time(9, 7))
    );
    assert!(runtime.dom().by_id("picker-minute-wheel-lane").is_some());
    runtime
        .dispatch(Event::PointerUp {
            x,
            y: middle - wheel.height / 3.,
        })
        .unwrap();
    draw(&mut runtime);
    assert_eq!(
        state(&runtime).input().validation().candidate(),
        Some(time(9, 8))
    );
}

#[test]
fn scroll_layout_constrains_typography_and_reflows_controls_on_narrow_screens() {
    use ClockFormat::{TwelveHour, TwentyFourHour};
    use TimeInputPresentation::{Inline, Modal};
    let layout = |w, h, scale| time_scroll_layout(w, h, scale, TwelveHour, Inline);
    for (w, h, scale) in [
        (f32::NAN, 600., 1.),
        (400., f32::INFINITY, 1.),
        (180., 600., 1.),
        (800., 900., 4.),
    ] {
        assert!(layout(w, h, scale).is_none());
    }
    assert_eq!(layout(400., 600., f32::NAN), layout(400., 600., 1.));
    let scaled = layout(480., 600., 1.4).unwrap();
    assert!(scaled.row_height > layout(480., 600., 1.).unwrap().row_height);
    for clock in [TwelveHour, TwentyFourHour] {
        let plan = time_scroll_layout(240., 600., 1., clock, Inline).unwrap();
        assert!(plan.inline_toggle_below);
        assert_eq!(plan.period_below, clock == TwelveHour);
        assert!(plan.content_width <= 240.);
        let mut app = App::new(Inline, clock, 1.);
        app.viewport.width = 240. + 56.;
        let rt = start(app);
        let hour = visible_rect(&rt, HOUR);
        let keyboard = visible_rect(&rt, "picker-use-input");
        assert!(keyboard.y >= hour.y + hour.height);
        assert!(keyboard.x >= 28. && keyboard.x + keyboard.width <= 268.);
        if clock == TwelveHour {
            let am = visible_rect(&rt, "picker-am");
            assert!(am.y >= hour.y + hour.height);
        }
    }
    let modal = time_scroll_layout(280., 640., 1., TwelveHour, Modal).unwrap();
    assert!(modal.period_below);
    assert!(!modal.inline_toggle_below);
    let wider = time_scroll_layout(320., 640., 1., TwelveHour, Modal).unwrap();
    assert!(!wider.period_below);
}

#[test]
fn disabled_modal_focuses_cancel_and_never_exposes_an_adjustable_wheel() {
    let mut app = App::new(TimeInputPresentation::Modal, ClockFormat::TwelveHour, 1.);
    app.disabled = true;
    app.forced = true;
    let mut rt = start(app);
    open(&mut rt);
    assert_eq!(rt.focused(), Some("picker-cancel"));
    for part in [HOUR, MINUTE] {
        let id = rt.dom().by_id(part).unwrap();
        assert!(rt
            .accessibility_frame()
            .unwrap()
            .adjustment_target(id)
            .is_none());
    }
    assert!(rt.activate("picker-cancel").unwrap());
    draw(&mut rt);
    assert!(rt.app().state.is_none());
    assert_eq!(rt.app().commits, 0);
}

#[test]
fn horizontal_motion_across_a_wheel_cancels_without_accepting_a_neighbor() {
    let mut rt = start(App::new(
        TimeInputPresentation::Inline,
        ClockFormat::TwentyFourHour,
        1.,
    ));
    let wheel = visible_rect(&rt, MINUTE);
    let x = wheel.x + wheel.width * 0.5;
    let y = wheel.y + wheel.height * 0.5;
    rt.dispatch(Event::PointerDown { x, y }).unwrap();
    rt.dispatch(Event::PointerMove {
        x: x + 45.,
        y: y + 18.,
    })
    .unwrap();
    rt.dispatch(Event::PointerUp {
        x: x + 70.,
        y: y + 30.,
    })
    .unwrap();
    draw(&mut rt);
    assert_eq!(state(&rt).column(TimeField::Minute).preview, None);
    assert_eq!(
        state(&rt).input().validation().candidate(),
        Some(time(9, 7))
    );
    assert_eq!(rt.app().commits, 0);
}

#[test]
fn a_declined_shift_arrow_must_not_adjust_the_wheel_in_the_opposite_direction() {
    let mut rt = start(App::new(
        TimeInputPresentation::Inline,
        ClockFormat::TwentyFourHour,
        1.,
    ));
    projected_focus(&mut rt, HOUR);
    let hour = |rt: &Runtime<App>| {
        node(rt, HOUR)
            .accessibility_adjustable()
            .unwrap()
            .value
            .unwrap()
    };
    let initial = hour(&rt);
    let id = rt.dom().by_id(HOUR).unwrap();
    let target = rt.accessibility_frame().unwrap().focus_target(id).unwrap();
    for (key, edit) in [
        (Key::ArrowUp, EditKey::Up),
        (Key::ArrowDown, EditKey::Down),
        (Key::Home, EditKey::Home),
        (Key::End, EditKey::End),
    ] {
        let shifted = KeyPress::new(
            key,
            Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        );
        let fallback = Event::Edit {
            key: edit,
            extend: true,
            by_word: false,
        };
        let handled = rt.accessibility_key(&target, &shifted, fallback).unwrap();
        draw(&mut rt);
        assert_eq!(hour(&rt), initial);
        assert_eq!(rt.focused(), Some(HOUR));
        assert!(!handled);
    }
    projected_key(&mut rt, HOUR, Key::ArrowUp, edit(EditKey::Up));
    assert_eq!(hour(&rt), initial - 1.);
    projected_key(&mut rt, HOUR, Key::ArrowDown, edit(EditKey::Down));
    assert_eq!(hour(&rt), initial);
}

#[test]
fn an_invalid_typed_minute_stays_unset_and_announces_the_error_until_corrected() {
    use surface_material::TimeInputEvent;
    let mut app = App::new(
        TimeInputPresentation::Inline,
        ClockFormat::TwentyFourHour,
        1.,
    );
    app.forced = true;
    let mut rt = start(app);
    for event in [
        TimeScrollEvent::Show(TimeScrollMode::Input),
        TimeScrollEvent::Input(TimeInputEvent::Edit(TimeField::Minute, "67".into())),
        TimeScrollEvent::Input(TimeInputEvent::Confirm),
        TimeScrollEvent::Show(TimeScrollMode::Scroll),
    ] {
        rt.apply(Message::Picker(event)).unwrap();
        draw(&mut rt);
    }
    let minute = node(&rt, MINUTE).accessibility_adjustable().unwrap();
    assert_eq!(minute.value, None);
    assert_eq!(minute.value_text.as_deref(), Some("無效的時間"));
    assert_eq!(state(&rt).input().raw(TimeField::Minute), "67");
    assert_eq!(rt.app().saved, time(9, 7));
    assert_eq!(rt.app().commits, 0);

    rt.apply(Message::Picker(TimeScrollEvent::Pick {
        field: TimeField::Minute,
        value: 59,
    }))
    .unwrap();
    draw(&mut rt);
    let corrected = node(&rt, MINUTE).accessibility_adjustable().unwrap();
    assert_eq!(corrected.value, Some(59.));
    assert_eq!(corrected.value_text.as_deref(), Some("59"));
    assert_eq!(state(&rt).input().displayed_error(TimeField::Minute), None);
    assert_eq!(rt.app().commits, 0);
    rt.apply(Message::Picker(TimeScrollEvent::Input(
        TimeInputEvent::Confirm,
    )))
    .unwrap();
    assert_eq!(rt.app().saved, time(9, 59));
    assert_eq!(rt.app().commits, 1);
}
