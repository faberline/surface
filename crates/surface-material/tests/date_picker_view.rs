use surface::{
    Color, ExtendedPaintOp, GridRole, Length, Node, PaintOp, Rect, Role, Style, TextMeasurer,
};
use surface_app::{
    Application, EditKey, Event, Runtime, SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, CivilDate, DateBounds, DateInputFormat, DateInputOrder,
    DateInputSeparator, DatePickerConstraints, DatePickerEffect, DatePickerEvent, DatePickerLabels,
    DatePickerLayout, DatePickerLocale, DatePickerMode, DatePickerOptions, DatePickerSession,
    Theme, Weekday,
};

const PICKER: &str = "picker";
const SELECTED: &str = "picker-day-2024-02-28";
const TODAY: &str = "picker-day-2024-02-29";
const VIEWPORT: Rect = Rect {
    x: 0.,
    y: 0.,
    width: 320.,
    height: 400.,
};

const LABELS: DatePickerLabels<'static> = DatePickerLabels {
    title: "選擇日期",
    input_name: "日期",
    previous_month: "上個月",
    next_month: "下個月",
    choose_year: "選擇年份",
    edit_mode: "輸入日期",
    calendar_mode: "顯示行事曆",
    confirm: "確定",
    cancel: "取消",
    save: "儲存",
    close: "關閉",
};

fn date(year: u16, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).unwrap()
}

fn constraints() -> DatePickerConstraints<'static> {
    DatePickerConstraints {
        bounds: DateBounds::new(date(1, 1, 1), date(9999, 12, 31)).unwrap(),
        allowed_date: Some(&|value| value != date(2024, 2, 27)),
    }
}

fn locale() -> DatePickerLocale<'static> {
    DatePickerLocale {
        direction: LayoutDirection::RightToLeft,
        first_weekday: Weekday::Sunday,
        input_format: DateInputFormat {
            order: DateInputOrder::YearMonthDay,
            separator: DateInputSeparator::Slash,
        },
        format_hint: "YYYY/MM/DD",
        weekday_short: ["一", "二", "三", "四", "五", "六", "日"],
        weekday_full: [
            "星期一",
            "星期二",
            "星期三",
            "星期四",
            "星期五",
            "星期六",
            "星期日",
        ],
        month_title: &|month| format!("{}年{}月", month.year(), month.month()),
        date_headline: &|value| value.to_string(),
        date_name: &|value| value.to_string(),
        error_text: &|error| format!("{error:?}"),
    }
}

#[derive(Clone)]
enum Message {
    Open,
    Picker(DatePickerEvent),
    Swipe(surface_material::DatePickerSwipeInput),
}

#[derive(Default)]
struct Demo {
    session: Option<DatePickerSession>,
    layout: DatePickerLayout,
    viewport: Option<Rect>,
    committed: Option<CivilDate>,
    forced: bool,
    no_gray: bool,
    swipe: Option<surface_material::DatePickerSwipe>,
    queue: Option<surface_app::Queue<Message>>,
}

impl Application for Demo {
    type Message = Message;

    fn update(&mut self, message: Message) {
        let effect = match message {
            Message::Open => {
                self.session = Some(DatePickerSession::new(
                    Some(date(2024, 2, 28)),
                    date(2024, 2, 29),
                    constraints(),
                    &locale(),
                    DatePickerMode::Calendar,
                ));
                return;
            }
            Message::Swipe(event) => {
                let Some((swipe, session)) = self.swipe.as_mut().zip(self.session.as_mut()) else {
                    return;
                };
                swipe.apply(event, session, constraints(), &locale())
            }
            Message::Picker(event) => {
                let Some(session) = self.session.as_mut() else {
                    return;
                };
                session.apply(event, constraints(), &locale())
            }
        };
        match effect {
            DatePickerEffect::Commit(value) => {
                self.committed = Some(value);
                self.session = None;
            }
            DatePickerEffect::Dismiss => self.session = None,
            DatePickerEffect::None => {}
        }
    }

    fn attach_queue(&mut self, queue: surface_app::Queue<Message>) {
        self.queue = Some(queue);
    }
    fn animation_frame(
        &mut self,
        frame: surface_app::AnimationFrame<'_>,
    ) -> surface_app::AnimationUpdate {
        let Some((swipe, session)) = self.swipe.as_mut().zip(self.session.as_mut()) else {
            return Default::default();
        };
        swipe.observe(
            PICKER,
            &frame,
            session,
            constraints(),
            &locale(),
            self.queue.as_ref().unwrap(),
        )
    }

    fn text_scale(&self) -> f32 {
        2.
    }

    fn view(&self) -> View<Message> {
        let opener = View::new(
            Node::new(Role::Button, "開啟日期")
                .id("open")
                .styled(Style::row().height(Length::Px(48.))),
        )
        .on_press(Message::Open);
        let picker = self.session.as_ref().map(|session| {
            let options = DatePickerOptions {
                id: PICKER,
                today: date(2024, 2, 29),
                constraints: constraints(),
                locale: &locale(),
                labels: &LABELS,
                layout: self.layout,
                viewport: self.viewport.unwrap_or(VIEWPORT),
                restore_focus_to: (self.layout == DatePickerLayout::Adaptive).then_some("open"),
            };
            if self.forced {
                let mut colors = system_colors();
                if self.no_gray {
                    colors.disabled_text = None;
                }
                if let Some(swipe) = &self.swipe {
                    return Theme::dark().swipeable_date_picker_with_system_colors(
                        options,
                        session,
                        swipe,
                        Message::Swipe,
                        colors,
                    );
                }
                Theme::dark().date_picker_with_system_colors(
                    options,
                    session,
                    Message::Picker,
                    colors,
                )
            } else {
                Theme::dark().date_picker(options, session, Message::Picker)
            }
        });
        View::new(Node::new(Role::Window, "Test")).children(std::iter::once(opener).chain(picker))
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
    .with_field(SystemColorPair {
        background: Color(80, 81, 82, 255),
        foreground: Color(200, 201, 202, 255),
    })
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, content: &str, size: f32, max_width: Option<f32>) -> (f32, f32) {
        let width = content.chars().count() as f32 * size * 0.82;
        let fitted = width.min(max_width.unwrap_or(width));
        let lines = (width / fitted.max(1.)).ceil().max(1.);
        (fitted, size * 1.5 * lines)
    }
}

fn node<'a>(runtime: &'a Runtime<Demo>, name: &str) -> &'a Node {
    runtime
        .dom()
        .get(runtime.dom().by_id(name).unwrap())
        .unwrap()
}

fn rect(runtime: &Runtime<Demo>, name: &str) -> Rect {
    let id = runtime.dom().by_id(name).unwrap();
    runtime.computed().unwrap().nodes[id.index()].bounds
}

fn render(runtime: &mut Runtime<Demo>) {
    runtime
        .render(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
}

#[test]
fn wheel_over_compact_date_routes_each_axis_to_its_scroller() {
    let mut runtime = Runtime::new(Demo::default()).unwrap();
    render(&mut runtime);
    runtime.activate("open").unwrap();
    render(&mut runtime);

    let body_id = "picker-body";
    let grid_id = "picker-grid-scroll";
    let body_before = runtime.scroll_metrics(body_id).unwrap().offset;
    let grid_before = runtime.scroll_metrics(grid_id).unwrap().offset;
    let confirm = rect(&runtime, "picker-confirm");
    assert!(body_before.1 >= 48.);
    assert!(grid_before.0 >= 8.);

    let mut wheel = |delta_x, delta_y| {
        let date = rect(&runtime, SELECTED);
        assert!(rect(&runtime, body_id).contains(date.x + 24., date.y + 24.));
        runtime
            .dispatch(Event::Scroll {
                x: date.x + 24.,
                y: date.y + 24.,
                delta_x,
                delta_y,
            })
            .unwrap();
        render(&mut runtime);
        (
            runtime.scroll_metrics(body_id).unwrap().offset,
            runtime.scroll_metrics(grid_id).unwrap().offset,
        )
    };

    let (body, grid) = wheel(-8., 0.);
    assert_eq!(body, body_before);
    assert_eq!(grid, (grid_before.0 - 8., grid_before.1));

    let (body, grid_after) = wheel(0., -48.);
    assert_eq!(body, (body_before.0, body_before.1 - 48.));
    assert_eq!(grid_after, grid);
    assert_eq!(rect(&runtime, "picker-confirm"), confirm);
}

#[test]
fn compact_rtl_keeps_grid_geometry_focus_and_draft_independent() {
    let mut runtime = Runtime::new(Demo::default()).unwrap();
    render(&mut runtime);
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some("open"));
    runtime.activate("open").unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some(SELECTED));
    assert_eq!(rect(&runtime, PICKER), VIEWPORT);
    assert_eq!(rect(&runtime, "picker-grid-scroll").width, 320.);
    assert_eq!(rect(&runtime, "picker-grid").width, 336.);
    assert_eq!(rect(&runtime, SELECTED).width, 48.);
    assert_eq!(rect(&runtime, SELECTED).height, 48.);
    assert_eq!(rect(&runtime, "picker-day-2024-02-28-face").width, 40.);
    assert!(rect(&runtime, "picker-confirm").height >= 48.);
    assert_eq!(node(&runtime, SELECTED).is_selected(), Some(true));
    assert_eq!(node(&runtime, TODAY).is_selected(), Some(false));
    assert!(node(&runtime, TODAY).is_current_date());
    assert!(node(&runtime, "picker-day-2024-02-27").is_disabled());
    assert_eq!(node(&runtime, "picker-weekday-0").name(), "星期日");
    let parent = runtime
        .dom()
        .get(node(&runtime, SELECTED).parent().unwrap())
        .unwrap();
    assert_eq!(parent.accessibility_grid_role(), Some(GridRole::Row));

    runtime
        .dispatch(Event::Edit {
            key: EditKey::Left,
            extend: false,
            by_word: false,
        })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some(TODAY));
    assert_eq!(
        runtime.app().session.as_ref().unwrap().draft(),
        Some(date(2024, 2, 28))
    );
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert!(!runtime.focused().unwrap().starts_with("picker-day-"));

    runtime.activate("picker-month").unwrap();
    render(&mut runtime);
    let years = runtime
        .dom()
        .iter()
        .filter(|(_, node)| {
            node.stable_id().is_some_and(|id| {
                id.strip_prefix("picker-year-")
                    .is_some_and(|name| name.parse::<u16>().is_ok())
            })
        })
        .count();
    assert_eq!(years, 72);
    assert_eq!(
        runtime.app().session.as_ref().unwrap().mode(),
        DatePickerMode::Year
    );
    assert_eq!(runtime.focused(), Some("picker-year-2024"));
    let year = rect(&runtime, "picker-year-2024");
    let body = rect(&runtime, "picker-body");
    assert_eq!(year.intersect(body), year);
    let opened_at = runtime.scroll_metrics("picker-body").unwrap().offset.1;
    runtime
        .dispatch(Event::Scroll {
            x: year.x + year.width / 2.,
            y: year.y + year.height / 2.,
            delta_x: 0.,
            delta_y: -48.,
        })
        .unwrap();
    render(&mut runtime);
    let scrolled_to = runtime.scroll_metrics("picker-body").unwrap().offset.1;
    assert!(scrolled_to < opened_at);
    render(&mut runtime);
    assert_eq!(
        runtime.scroll_metrics("picker-body").unwrap().offset.1,
        scrolled_to
    );
    for (key, target) in [
        (EditKey::Down, "picker-year-2027"),
        (EditKey::PageDown, "picker-year-2099"),
    ] {
        runtime
            .dispatch(Event::Edit {
                key,
                extend: false,
                by_word: false,
            })
            .unwrap();
        render(&mut runtime);
        assert_eq!(runtime.focused(), Some(target));
    }
    runtime.activate("picker-mode").unwrap();
    render(&mut runtime);
    assert_eq!(
        node(&runtime, "picker-input").text_value(),
        Some("2024/02/28")
    );
    assert_eq!(
        node(&runtime, "picker-input").description_text_target(),
        Some("picker-hint")
    );
    runtime.activate("picker-cancel").unwrap();
    assert!(runtime.app().session.is_none());
    assert_eq!(runtime.focused(), Some("open"));
}

#[test]
fn forced_calendar_preserves_dates_focus_and_accepted_ripple() {
    let mut runtime = Runtime::new(Demo {
        forced: true,
        ..Demo::default()
    })
    .unwrap();
    runtime.set_time(0.);
    render(&mut runtime);
    runtime.activate("open").unwrap();
    render(&mut runtime);
    let c = system_colors();
    assert_eq!(
        node(&runtime, PICKER).style().background,
        c.canvas.background
    );
    assert_eq!(
        node(&runtime, "picker-day-2024-02-28-face")
            .style()
            .background,
        c.highlight.background
    );
    assert_eq!(
        node(&runtime, "picker-day-2024-02-29-face")
            .style()
            .border_color,
        c.canvas.foreground
    );
    assert!(node(&runtime, "picker-day-2024-02-27").is_disabled());
    assert_eq!(runtime.focused(), Some(SELECTED));
    let hit = rect(&runtime, TODAY);
    let (x, y) = (hit.x + 24., hit.y + 24.);
    runtime.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    runtime
        .render_extended(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    // A touch ripple starts 150 ms after the first frame.
    runtime.set_time(250.);
    let frame = runtime
        .render_extended(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    assert!(frame.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color().3 > 0 && path.color().3 < 255)));
    assert!(runtime.cancel_pointer().unwrap());
    runtime.dispatch_touch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(
        runtime.app().session.as_ref().unwrap().draft(),
        Some(date(2024, 2, 28))
    );
    runtime.set_reduced_motion(true);
    runtime.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    let frame = runtime
        .render_extended(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    assert!(!frame.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color().3 > 0 && path.color().3 < 255)));
    assert!(frame.ops().iter().any(|op| matches!(op, ExtendedPaintOp::Legacy(PaintOp::Quad { color, .. } | PaintOp::Shape { color, .. }) if *color == Color(240,241,242,26))));
    runtime.dispatch_touch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(
        runtime.app().session.as_ref().unwrap().draft(),
        Some(date(2024, 2, 29))
    );
    render(&mut runtime);
    runtime.activate("picker-month").unwrap();
    render(&mut runtime);
    assert!(node(&runtime, "picker-year-2024").has_press_ripple());
    for _ in 0..12 {
        if runtime.focused() == Some("picker-year-2024") {
            break;
        }
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        render(&mut runtime);
    }
    assert_eq!(runtime.focused(), Some("picker-year-2024"));
    runtime.set_reduced_motion(false);
    let year = rect(&runtime, "picker-year-2024");
    let (x, y) = (year.x + year.width / 2., year.y + year.height / 2.);
    runtime.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    runtime.set_time(200.);
    runtime
        .render_extended(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    // A touch ripple starts 150 ms after the first frame.
    runtime.set_time(450.);
    let wave = runtime
        .render_extended(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    assert!(wave.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color().3 > 0 && path.color().3 < 255)));
    assert!(runtime.cancel_pointer().unwrap());
    runtime.dispatch_touch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(
        runtime.app().session.as_ref().unwrap().mode(),
        DatePickerMode::Year
    );
}

#[test]
fn forced_range_has_distinct_endpoints_and_outlined_band() {
    use surface_material::{
        CivilDateRange, DateRangeConstraints, DateRangeMode, DateRangePickerInput,
        DateRangePickerLabels, DateRangePickerOptions, DateRangePickerSession,
    };
    struct RangeDemo(DateRangePickerSession);
    impl Application for RangeDemo {
        type Message = DateRangePickerInput;
        fn update(&mut self, input: Self::Message) {
            self.0.apply(
                input,
                DateRangeConstraints {
                    dates: constraints(),
                    allowed_span: None,
                },
                &locale(),
            );
        }
        fn view(&self) -> View<Self::Message> {
            let loc = locale();
            let labels = DateRangePickerLabels {
                title: "範圍",
                start: "開始",
                end: "結束",
                edit_mode: "輸入",
                calendar_mode: "日曆",
                save: "儲存",
                close: "關閉",
                previous_month: "上個月",
                next_month: "下個月",
                calendar: "日曆",
                summary: &|start, end| format!("{start:?} – {end:?}"),
                day_name: &|date, _| date.to_string(),
                pair_error: &|error| format!("{error:?}"),
            };
            Theme::dark().date_range_picker_with_system_colors(
                DateRangePickerOptions {
                    id: "range",
                    today: date(2024, 2, 29),
                    constraints: DateRangeConstraints {
                        dates: constraints(),
                        allowed_span: None,
                    },
                    locale: &loc,
                    labels: &labels,
                    viewport: VIEWPORT,
                    restore_focus_to: None,
                },
                &self.0,
                |input| input,
                system_colors(),
            )
        }
    }
    let policy = DateRangeConstraints {
        dates: constraints(),
        allowed_span: None,
    };
    let range = CivilDateRange::new(date(2024, 2, 25), date(2024, 2, 29)).unwrap();
    let session = DateRangePickerSession::new(
        Some(range),
        date(2024, 2, 29),
        policy,
        &locale(),
        DateRangeMode::Calendar,
    );
    let mut runtime = Runtime::new(RangeDemo(session)).unwrap();
    runtime
        .render(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    let dom = runtime.dom();
    let get = |id| dom.get(dom.by_id(id).unwrap()).unwrap();
    assert_eq!(
        get("range").style().background,
        system_colors().canvas.background
    );
    assert_eq!(
        get("range-day-2024-02-25-face").style().background,
        system_colors().highlight.background
    );
    assert_eq!(
        get("range-day-2024-02-29-face").style().background,
        system_colors().highlight.background
    );
    let band = dom
        .iter()
        .find(|(_, node)| node.stable_id().is_some_and(|id| id.ends_with("-band")))
        .unwrap()
        .1;
    assert_eq!(band.style().background, system_colors().canvas.background);
    assert_eq!(band.style().border_color, system_colors().canvas.foreground);
    let session = DateRangePickerSession::new(
        Some(range),
        date(2024, 2, 29),
        policy,
        &locale(),
        DateRangeMode::Input,
    );
    let mut input = Runtime::new(RangeDemo(session)).unwrap();
    input
        .render(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    for id in ["range-start-input", "range-end-input"] {
        let node = input.dom().get(input.dom().by_id(id).unwrap()).unwrap();
        assert_eq!(
            node.style().background,
            system_colors().field.unwrap().background
        );
        assert_eq!(
            node.style().foreground,
            system_colors().field.unwrap().foreground
        );
    }
    input
        .apply(DateRangePickerInput::Date(
            surface_material::DateRangeEvent::Edit(
                surface_material::DateRangeEndpoint::End,
                "2024/02/24".into(),
            ),
        ))
        .unwrap();
    input
        .apply(DateRangePickerInput::Date(
            surface_material::DateRangeEvent::SetMode(DateRangeMode::Calendar),
        ))
        .unwrap();
    input
        .render(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    let marker = input.dom().by_id("range-range-error-indicator").unwrap();
    assert!(!input.dom().get(marker).unwrap().is_focusable());
    assert!(input
        .accessibility_frame()
        .unwrap()
        .focus_target(marker)
        .is_none());
}

#[test]
fn forced_fallback_paints_disabled_dashes_and_passive_error_mark() {
    let mut normal = Runtime::new(Demo::default()).unwrap();
    render(&mut normal);
    normal.activate("open").unwrap();
    render(&mut normal);
    assert!(normal
        .dom()
        .by_id("picker-day-2024-02-27-disabled-cue")
        .is_none());
    let mut runtime = Runtime::new(Demo {
        forced: true,
        no_gray: true,
        ..Demo::default()
    })
    .unwrap();
    render(&mut runtime);
    runtime.activate("open").unwrap();
    let frame = runtime
        .render_extended(VIEWPORT.width, VIEWPORT.height, &mut Metrics)
        .unwrap();
    let disabled = "picker-day-2024-02-27";
    assert!(node(&runtime, disabled).is_disabled());
    assert!(!node(&runtime, "picker-day-2024-02-27-disabled-cue").is_focusable());
    let face = rect(&runtime, "picker-day-2024-02-27-face");
    let expected = system_colors().canvas.foreground;
    assert!(frame.ops().iter().any(|op| matches!(op,
        ExtendedPaintOp::Legacy(PaintOp::Quad { rect, color, .. })
        if *color == expected && rect.width == 16. && rect.height == 2. && rect.x >= face.x && rect.x + rect.width <= face.x + face.width
    )));
    runtime.activate("picker-mode").unwrap();
    runtime
        .apply(Message::Picker(DatePickerEvent::Edit("2024/02/30".into())))
        .unwrap();
    runtime
        .apply(Message::Picker(DatePickerEvent::FinishEditing))
        .unwrap();
    render(&mut runtime);
    assert!(runtime.app().session.as_ref().unwrap().error().is_some());
    assert!(!node(&runtime, "picker-error-indicator").is_focusable());
    assert_eq!(
        node(&runtime, "picker-input").description_text_target(),
        Some("picker-error")
    );
    let indicator = runtime.dom().by_id("picker-error-indicator").unwrap();
    assert!(runtime
        .accessibility_frame()
        .unwrap()
        .focus_target(indicator)
        .is_none());
}

#[test]
fn explicit_dialog_and_fullscreen_editors_commit_only_a_valid_plain_enter() {
    use surface_app::{Key, KeyOutcome, KeyPress, KeyStroke, Modifiers};

    let enter = |rt: &mut Runtime<Demo>, modifiers| {
        let stroke = KeyStroke::from(KeyPress::new(Key::Enter, modifiers));
        let outcome = rt.key_stroke(&stroke, || None).unwrap();
        rt.key_released(&Key::Enter);
        outcome
    };
    let replace = |rt: &mut Runtime<Demo>, input: &str| {
        rt.dispatch(Event::Edit {
            key: EditKey::SelectAll,
            by_word: false,
            extend: false,
        })
        .unwrap();
        rt.dispatch(Event::Text(input.to_owned())).unwrap();
    };
    for (layout, width, height, forced) in [
        (DatePickerLayout::Dialog, 840., 760., true),
        (DatePickerLayout::Dialog, 312., 340., false),
        (DatePickerLayout::FullScreen, 268., 600., false),
    ] {
        let mut rt = Runtime::new(Demo {
            layout,
            viewport: Some(Rect::new(0., 0., width, height)),
            forced,
            ..Demo::default()
        })
        .unwrap();
        let draw = |rt: &mut Runtime<Demo>| {
            rt.render(width, height, &mut Metrics).unwrap();
        };
        draw(&mut rt);
        assert!(rt.activate("open").unwrap());
        draw(&mut rt);
        let action = if layout == DatePickerLayout::Dialog {
            LABELS.confirm
        } else {
            LABELS.save
        };
        assert_eq!(node(&rt, "picker-confirm").name(), action);
        assert!(rt.activate("picker-mode").unwrap());
        draw(&mut rt);
        rt.activate("picker-input").unwrap();
        assert_eq!(rt.focused(), Some("picker-input"));
        replace(&mut rt, "2024/02/30");
        draw(&mut rt);
        assert!(matches!(
            enter(&mut rt, Modifiers::default()),
            KeyOutcome::Consumed
        ));
        draw(&mut rt);
        assert!(rt.app().session.as_ref().unwrap().error().is_some());
        assert!(node(&rt, "picker-confirm").is_disabled());
        assert_eq!(rt.app().committed, None);

        replace(&mut rt, "2024/02/29");
        draw(&mut rt);
        enter(
            &mut rt,
            Modifiers {
                shift: true,
                ..Default::default()
            },
        );
        assert_eq!(rt.app().committed, None);
        assert_eq!(rt.app().session.as_ref().unwrap().raw_input(), "2024/02/29");
        assert!(matches!(
            enter(&mut rt, Modifiers::default()),
            KeyOutcome::Consumed
        ));
        draw(&mut rt);
        assert_eq!(rt.app().committed, Some(date(2024, 2, 29)));
        assert!(rt.dom().by_id(PICKER).is_none());
    }
}

#[test]
fn swipeable_forced_calendar_keeps_selection_a_draft_until_confirmation() {
    let mut rt = Runtime::new(Demo {
        forced: true,
        swipe: Some(surface_material::DatePickerSwipe::new()),
        ..Demo::default()
    })
    .unwrap();
    rt.set_time(0.);
    render(&mut rt);
    rt.activate("open").unwrap();
    render(&mut rt);
    rt.set_time(16.);
    render(&mut rt);
    assert_eq!(
        node(&rt, PICKER).style().background,
        system_colors().canvas.background
    );
    assert!(rt.activate("picker-day-2024-02-27").is_err());
    rt.activate(TODAY).unwrap();
    render(&mut rt);
    assert_eq!(node(&rt, TODAY).is_selected(), Some(true));
    assert_eq!(node(&rt, SELECTED).is_selected(), Some(false));
    assert_eq!(rt.app().committed, None);
    assert!(rt.activate("picker-confirm").unwrap());
    render(&mut rt);
    assert_eq!(rt.app().committed, Some(date(2024, 2, 29)));
    assert!(rt.dom().by_id(PICKER).is_none());
    assert_eq!(rt.focused(), Some("open"));
}
