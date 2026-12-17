use surface::{Color, GridRole, Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    AnimationFrame, AnimationUpdate, Application, EditKey, Event, FrameInput, InputAnimationUpdate,
    Key, KeyPress, Modifiers, Runtime, SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, CivilDate, DateBounds, DateInputFormat, DateInputOrder,
    DateInputSeparator, DatePickerConstraints, DatePickerEffect, DatePickerLocale,
    DockedDatePickerEvent, DockedDatePickerLabels, DockedDatePickerMode, DockedDatePickerOptions,
    DockedDatePickerState, Theme, Weekday, YearMonth,
};

const WIDTH: f32 = 320.;
const HEIGHT: f32 = 640.;
const INPUT: &str = "docked-input";
const FIELD: &str = "docked-field";
const TRIGGER: &str = "docked-calendar-trigger";
const POPUP: &str = "docked-popup";
const LABELS: DockedDatePickerLabels<'static> = DockedDatePickerLabels {
    input_name: "日期",
    calendar: "開啟行事曆",
    previous_month: "上個月",
    next_month: "下個月",
    choose_month: "選擇月份",
    choose_year: "選擇年份",
    month_name: &|month| format!("{}月", month.month()),
};

fn date(year: u16, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).unwrap()
}

fn constraints() -> DatePickerConstraints<'static> {
    DatePickerConstraints {
        bounds: DateBounds::new(date(2024, 1, 1), date(2030, 12, 31)).unwrap(),
        allowed_date: None,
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

struct Demo {
    picker: DockedDatePickerState,
    limits: DatePickerConstraints<'static>,
    year_labels: Option<[&'static str; 2]>,
    restore: Option<&'static str>,
    direction: LayoutDirection,
    width: f32,
    scale: f32,
    month_name: &'static dyn Fn(YearMonth) -> String,
    anchor: Option<Rect>,
    commits: usize,
    forced: bool,
}

impl Demo {
    fn locale(&self) -> DatePickerLocale<'static> {
        DatePickerLocale {
            direction: self.direction,
            ..locale()
        }
    }

    fn record(&mut self, result: DatePickerEffect) {
        self.commits += usize::from(matches!(result, DatePickerEffect::Commit(_)));
    }
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            limits: constraints(),
            year_labels: None,
            restore: Some("previous"),
            picker: DockedDatePickerState::new(
                Some(date(2024, 2, 28)),
                date(2024, 2, 29),
                constraints(),
                &locale(),
            ),
            anchor: None,
            width: WIDTH,
            scale: 2.,
            month_name: LABELS.month_name,
            direction: LayoutDirection::RightToLeft,
            commits: 0,
            forced: false,
        }
    }
}

impl Application for Demo {
    type Message = DockedDatePickerEvent;

    fn update(&mut self, message: Self::Message) {
        let locale = self.locale();
        let effect = self
            .picker
            .apply(message, date(2024, 2, 29), self.limits, &locale);
        self.record(effect);
    }

    fn observes_frame_input(&self) -> bool {
        true
    }

    fn animation_frame_with_input(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
    ) -> InputAnimationUpdate {
        let mut moved = false;
        if let Some(layout) = frame.layout {
            let anchor = frame
                .dom
                .by_id(FIELD)
                .map(|field| layout.nodes[field.index()].bounds);
            moved = anchor != self.anchor;
            self.anchor = anchor;
        }
        let locale = self.locale();
        let (edited, effect) =
            self.picker
                .observe_input_focus(input.focused == Some(INPUT), self.limits, &locale);
        self.record(effect);
        InputAnimationUpdate {
            animation: AnimationUpdate {
                rebuild: moved || edited,
                request_next: false,
            },
            suppress_touch_activation: false,
        }
    }

    fn text_scale(&self) -> f32 {
        self.scale
    }

    fn view(&self) -> View<Self::Message> {
        let previous = View::new(
            Node::new(Role::Button, "工作區")
                .id("previous")
                .styled(Style::row().height(Length::Px(48.))),
        )
        .on_press(DockedDatePickerEvent::Dismiss);
        let options = DockedDatePickerOptions {
            id: "docked",
            today: date(2024, 2, 29),
            viewport: Rect::new(0., 0., self.width, HEIGHT),
            anchor: self.anchor,
            constraints: self.limits,
            locale: &self.locale(),
            labels: &DockedDatePickerLabels {
                month_name: self.month_name,
                ..LABELS
            },
            restore_focus_to: self.restore,
        };
        let docked = if let Some(names) = self.year_labels {
            Theme::dark().docked_date_picker_with_year_labels(
                options,
                &self.picker,
                |event| event,
                names,
                self.forced.then(system_colors),
            )
        } else if self.forced {
            Theme::dark().docked_date_picker_with_system_colors(
                options,
                &self.picker,
                |event| event,
                system_colors(),
            )
        } else {
            Theme::dark().docked_date_picker(options, &self.picker, |event| event)
        };
        View::new(Node::new(Role::Window, "Test")).children([previous, docked])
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

fn render(runtime: &mut Runtime<Demo>) {
    runtime
        .render(runtime.app().width, HEIGHT, &mut Metrics)
        .unwrap();
}

fn rect(runtime: &Runtime<Demo>, name: &str) -> Rect {
    let id = runtime.dom().by_id(name).unwrap();
    runtime.computed().unwrap().nodes[id.index()].bounds
}

#[test]
fn calendar_button_fits_inside_the_trailing_end_of_the_editor() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut runtime = Runtime::new(Demo {
            direction,
            ..Demo::default()
        })
        .unwrap();
        render(&mut runtime);
        let input = rect(&runtime, INPUT);
        let button = rect(&runtime, TRIGGER);
        assert_eq!(button.intersect(input), button);
        assert!(button.width >= 48. && button.height >= 48.);
        runtime.activate(INPUT).unwrap();
        runtime
            .dispatch(Event::Text("20012/02/290123456789".into()))
            .unwrap();
        let key = match direction {
            LayoutDirection::LeftToRight => EditKey::End,
            LayoutDirection::RightToLeft => EditKey::Home,
        };
        runtime
            .dispatch(Event::Edit {
                key,
                by_word: false,
                extend: false,
            })
            .unwrap();
        render(&mut runtime);
        let caret = runtime.input_snapshot().unwrap().caret.unwrap();
        match direction {
            LayoutDirection::LeftToRight => assert!(caret.x + caret.width <= button.x),
            LayoutDirection::RightToLeft => assert!(button.x + button.width <= caret.x),
        }
    }
}

#[test]
fn adjoining_september_dates_expose_their_own_month_in_the_october_calendar() {
    let october = date(2026, 10, 15);
    let mut runtime = Runtime::new(Demo {
        picker: DockedDatePickerState::new(Some(october), october, constraints(), &locale()),
        ..Demo::default()
    })
    .unwrap();
    render(&mut runtime);
    render(&mut runtime);
    runtime.activate(TRIGGER).unwrap();
    render(&mut runtime);
    assert!(runtime.dom().by_id("docked-week-4").is_some());
    assert!(runtime.dom().by_id("docked-week-5").is_none());
    let frame = runtime.accessibility_frame().unwrap();
    for day in 27..=30 {
        for (kind, month) in [("adjacent", 9), ("day", 10)] {
            let actual = date(2026, month, day);
            let id = runtime
                .dom()
                .by_id(&format!("docked-{kind}-{actual}"))
                .unwrap();
            let cell = frame.node(id).unwrap().node;
            assert_eq!(cell.accessibility_grid_role(), Some(GridRole::GridCell));
            assert_eq!(cell.name(), actual.to_string());
        }
    }
}

#[test]
fn month_and_year_arrows_fit_in_logical_order_and_browse_without_committing() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        for (width, scale) in [(360., 1.), (320., 2.)] {
            let leap = date(2024, 2, 29);
            let mut runtime = Runtime::new(Demo {
                picker: DockedDatePickerState::new(Some(leap), leap, constraints(), &locale()),
                width,
                scale,
                direction,
                ..Demo::default()
            })
            .unwrap();
            render(&mut runtime);
            render(&mut runtime);
            runtime.activate(TRIGGER).unwrap();
            render(&mut runtime);
            let header = rect(&runtime, "docked-header");
            let mut rows = Vec::new();
            for group in [
                ["docked-prev", "docked-month", "docked-next"],
                ["docked-prev-year", "docked-year", "docked-next-year"],
            ] {
                let controls = group.map(|id| rect(&runtime, id));
                for control in controls {
                    assert_eq!(
                        control.intersect(header),
                        control,
                        "{width} {direction:?} {group:?}"
                    );
                    assert!(control.width >= 48. && control.height >= 48.);
                }
                for pair in controls.windows(2) {
                    assert_eq!(pair[0].y, pair[1].y);
                    if direction == LayoutDirection::LeftToRight {
                        assert!(pair[0].x + pair[0].width <= pair[1].x);
                    } else {
                        assert!(pair[1].x + pair[1].width <= pair[0].x);
                    }
                }
                rows.push(controls[0].y);
            }
            if width < 360. {
                assert!(rows[1] >= rows[0] + 48.);
            } else {
                assert_eq!(rows[0], rows[1]);
            }
            let prev = runtime
                .dom()
                .get(runtime.dom().by_id("docked-prev-year").unwrap())
                .unwrap();
            assert!(prev.is_disabled());
            let next = runtime
                .dom()
                .get(runtime.dom().by_id("docked-next-year").unwrap())
                .unwrap();
            assert_eq!(next.name(), "選擇年份 2025");
            let next = rect(&runtime, "docked-next-year");
            let (x, y) = (next.x + next.width / 2., next.y + next.height / 2.);
            runtime.dispatch(Event::PointerDown { x, y }).unwrap();
            runtime.dispatch(Event::PointerUp { x, y }).unwrap();
            render(&mut runtime);
            assert_eq!(
                runtime.app().picker.calendar().active(),
                Some(date(2025, 2, 28))
            );
            runtime.activate("docked-prev-year").unwrap();
            render(&mut runtime);
            assert_eq!(runtime.app().picker.calendar().active(), Some(leap));
            for _ in 2024..2030 {
                assert!(runtime.activate("docked-next-year").unwrap());
                render(&mut runtime);
            }
            let next = runtime
                .dom()
                .get(runtime.dom().by_id("docked-next-year").unwrap())
                .unwrap();
            assert!(next.is_disabled());
            assert_eq!(
                runtime.app().picker.calendar().active(),
                Some(date(2030, 2, 28))
            );
            assert_eq!(runtime.app().picker.calendar().draft(), Some(leap));
            assert_eq!(runtime.app().picker.committed(), Some(leap));
            assert_eq!(runtime.app().commits, 0);
        }
    }
}

#[test]
fn wide_header_exposes_the_whole_hit_target_with_shaped_month_and_year_labels() {
    let mut text = surface_wgpu::TextSystem::default();
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        for month in [2, 9, 10] {
            for english in [false, true] {
                let selected = date(2026, month, 10);
                let mut demo = Demo {
                    picker: DockedDatePickerState::new(
                        Some(selected),
                        selected,
                        constraints(),
                        &locale(),
                    ),
                    direction,
                    width: 960.,
                    scale: 1.,
                    ..Demo::default()
                };
                if english {
                    demo.month_name = &|month| {
                        match month.month() {
                            2 => "February",
                            9 => "September",
                            10 => "October",
                            _ => unreachable!(),
                        }
                        .to_owned()
                    };
                }
                let mut runtime = Runtime::new(demo).unwrap();
                runtime.render(960., 844., &mut text).unwrap();
                runtime.render(960., 844., &mut text).unwrap();
                runtime.activate(TRIGGER).unwrap();
                runtime.render(960., 844., &mut text).unwrap();
                let layout = runtime.computed().unwrap();
                for control in ["prev", "month", "next", "prev-year", "year", "next-year"] {
                    let id = runtime.dom().by_id(&format!("docked-{control}")).unwrap();
                    let node = &layout.nodes[id.index()];
                    let bounds = node.bounds;
                    assert_eq!(
                        bounds.intersect(node.clip),
                        bounds,
                        "{control} {direction:?} {month} {english}"
                    );
                    assert!(bounds.width >= 48. && bounds.height >= 48.);
                    for x in [bounds.x + 0.25, bounds.x + bounds.width - 0.25] {
                        for y in [bounds.y + 0.25, bounds.y + bounds.height - 0.25] {
                            assert_eq!(
                                layout.hit_test(runtime.dom(), x, y),
                                Some(id),
                                "{control} {direction:?} {month} {english} {x} {y}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_narrow_header_reveals_each_arrow_during_keyboard_traversal() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let middle = date(2026, 2, 10);
        let mut runtime = Runtime::new(Demo {
            picker: DockedDatePickerState::new(Some(middle), middle, constraints(), &locale()),
            width: 128.,
            direction,
            ..Demo::default()
        })
        .unwrap();
        render(&mut runtime);
        render(&mut runtime);
        runtime.activate(TRIGGER).unwrap();
        render(&mut runtime);
        // Start at the month selector and visit the surrounding controls with Tab.
        assert!(runtime
            .key(&KeyPress::new(
                Key::Character("m".into()),
                Modifiers {
                    shift: true,
                    ..Modifiers::default()
                }
            ))
            .unwrap());
        runtime
            .dispatch(Event::FocusNext { reverse: true })
            .unwrap();
        for id in [
            "docked-prev",
            "docked-month",
            "docked-next",
            "docked-prev-year",
            "docked-year",
            "docked-next-year",
        ] {
            render(&mut runtime);
            assert_eq!(runtime.focused(), Some(id));
            let control = rect(&runtime, id);
            let header = rect(&runtime, "docked-header");
            assert_eq!(
                control.intersect(header),
                control,
                "{direction:?} {id} {header:?}"
            );
            runtime
                .dispatch(Event::FocusNext { reverse: false })
                .unwrap();
        }
    }
}

#[test]
fn shifted_page_keys_move_the_focused_day_across_a_leap_year() {
    let leap = date(2024, 2, 29);
    let mut runtime = Runtime::new(Demo {
        picker: DockedDatePickerState::new(Some(leap), leap, constraints(), &locale()),
        ..Demo::default()
    })
    .unwrap();
    render(&mut runtime);
    render(&mut runtime);
    runtime.activate(TRIGGER).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("docked-day-2024-02-29"));
    for (key, target) in [
        (EditKey::PageDown, "docked-day-2025-02-28"),
        (EditKey::PageUp, "docked-day-2024-02-29"),
    ] {
        runtime
            .dispatch(Event::Edit {
                key,
                by_word: false,
                extend: true,
            })
            .unwrap();
        render(&mut runtime);
        assert_eq!(runtime.focused(), Some(target));
    }
    assert_eq!(runtime.app().picker.committed(), Some(leap));
    assert_eq!(runtime.app().commits, 0);
}

#[test]
fn shift_shortcuts_focus_the_calendar_selectors_without_opening_lists() {
    let mut runtime = Runtime::new(Demo::default()).unwrap();
    render(&mut runtime);
    render(&mut runtime);
    let shifted = |letter: &str| {
        KeyPress::new(
            Key::Character(letter.into()),
            Modifiers {
                shift: true,
                ..Modifiers::default()
            },
        )
    };
    runtime.activate(INPUT).unwrap();
    assert!(!runtime.key(&shifted("M")).unwrap());
    assert_eq!(runtime.focused(), Some(INPUT));
    assert!(runtime.dom().by_id(POPUP).is_none());

    runtime.activate(TRIGGER).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("docked-day-2024-02-28"));
    for (letter, selector, choice, mode) in [
        (
            "M",
            "docked-month",
            "docked-month-02",
            DockedDatePickerMode::Month,
        ),
        (
            "y",
            "docked-year",
            "docked-year-2024",
            DockedDatePickerMode::Year,
        ),
    ] {
        assert!(runtime.key(&shifted(letter)).unwrap());
        assert_eq!(runtime.focused(), Some(selector));
        assert_eq!(
            runtime.app().picker.mode(),
            Some(DockedDatePickerMode::Calendar)
        );
        render(&mut runtime);
        let id = runtime.dom().by_id(selector).unwrap();
        let layout = &runtime.computed().unwrap().nodes[id.index()];
        assert_eq!(layout.bounds.intersect(layout.clip), layout.bounds);
        runtime.dispatch(Event::Activate).unwrap();
        render(&mut runtime);
        assert_eq!(runtime.app().picker.mode(), Some(mode));
        assert_eq!(runtime.focused(), Some(choice));
        assert!(!runtime.key(&shifted(letter)).unwrap());
        runtime.dispatch(Event::Cancel).unwrap();
        render(&mut runtime);
        assert_eq!(runtime.focused(), Some(selector));
    }
    assert_eq!(runtime.app().picker.raw_input(), "2024/02/28");
    assert_eq!(runtime.app().commits, 0);
}

#[test]
fn docked_pointer_open_and_month_list_keep_the_unsubmitted_editor_live() {
    let mut runtime = Runtime::new(Demo::default()).unwrap();
    render(&mut runtime);
    render(&mut runtime);
    assert!(runtime.dom().by_id(POPUP).is_none());
    for target in ["previous", INPUT, TRIGGER] {
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        assert_eq!(runtime.focused(), Some(target));
    }
    runtime
        .dispatch(Event::FocusNext { reverse: true })
        .unwrap();
    assert_eq!(runtime.focused(), Some(INPUT));
    runtime
        .dispatch(Event::Edit {
            key: EditKey::SelectAll,
            by_word: false,
            extend: false,
        })
        .unwrap();
    runtime.dispatch(Event::Text("2024/3/2".into())).unwrap();
    render(&mut runtime);

    let icon = rect(&runtime, TRIGGER);
    let (x, y) = (icon.x + icon.width / 2., icon.y + icon.height / 2.);
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some(INPUT));
    assert_eq!(runtime.app().commits, 0);
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    render(&mut runtime);
    assert_eq!(
        runtime.app().picker.mode(),
        Some(DockedDatePickerMode::Calendar)
    );
    assert_eq!(runtime.focused(), Some("docked-day-2024-02-28"));
    assert_eq!(runtime.app().picker.raw_input(), "2024/3/2");
    assert_eq!(runtime.app().commits, 0);
    let field = rect(&runtime, FIELD);
    let popup = rect(&runtime, POPUP);
    assert!(popup.y > field.y + field.height);
    assert_eq!(popup.width, WIDTH);
    let adjacent = runtime
        .dom()
        .get(runtime.dom().by_id("docked-adjacent-2024-01-28").unwrap())
        .unwrap();
    assert_eq!(adjacent.accessibility_grid_role(), Some(GridRole::GridCell));
    assert!(adjacent.is_disabled());
    assert!(!adjacent.is_focusable());
    for id in [
        "docked-prev",
        "docked-next",
        "docked-month",
        "docked-year",
        "docked-prev-year",
        "docked-next-year",
    ] {
        let control = rect(&runtime, id);
        assert!(
            control.width >= 48. && control.height >= 48.,
            "{id}: {control:?}"
        );
    }

    let month = rect(&runtime, "docked-month");
    let (x, y) = (month.x + month.width / 2., month.y + month.height / 2.);
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("docked-month-02"));
    runtime
        .dispatch(Event::Edit {
            key: EditKey::Down,
            by_word: false,
            extend: false,
        })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("docked-month-03"));
    assert!(runtime.activate("docked-month-03").unwrap());
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("docked-month"));
    assert_eq!(
        runtime.app().picker.mode(),
        Some(DockedDatePickerMode::Calendar)
    );
    assert_eq!(runtime.app().picker.calendar().month().month(), 3);
    assert_eq!(runtime.app().picker.committed(), Some(date(2024, 2, 28)));
    assert_eq!(runtime.app().commits, 0);

    assert!(runtime.activate("docked-day-2024-03-02").unwrap());
    render(&mut runtime);
    assert!(runtime.dom().by_id(POPUP).is_none());
    assert_eq!(runtime.focused(), Some(TRIGGER));
    assert_eq!(runtime.app().commits, 1);
    assert_eq!(runtime.app().picker.committed(), Some(date(2024, 3, 2)));
    assert_eq!(runtime.app().picker.raw_input(), "2024/03/02");
}

#[test]
fn forced_docked_keeps_field_popup_and_year_control() {
    let mut runtime = Runtime::new(Demo {
        forced: true,
        ..Demo::default()
    })
    .unwrap();
    render(&mut runtime);
    render(&mut runtime);
    let get = |runtime: &Runtime<Demo>, id| {
        runtime
            .dom()
            .get(runtime.dom().by_id(id).unwrap())
            .unwrap()
            .style()
            .clone()
    };
    let c = system_colors();
    assert_eq!(get(&runtime, INPUT).background, c.field.unwrap().background);
    assert_eq!(get(&runtime, INPUT).foreground, c.field.unwrap().foreground);
    runtime.activate(TRIGGER).unwrap();
    render(&mut runtime);
    assert_eq!(get(&runtime, POPUP).background, c.canvas.background);
    assert_eq!(get(&runtime, POPUP).border_color, c.canvas.foreground);
    assert_eq!(
        get(&runtime, "docked-day-2024-02-28-face").background,
        c.highlight.background
    );
    runtime.activate("docked-year").unwrap();
    render(&mut runtime);
    let year = runtime
        .dom()
        .get(runtime.dom().by_id("docked-year-2024").unwrap())
        .unwrap();
    assert!(year.has_press_ripple());
    assert_eq!(runtime.focused(), Some("docked-year-2024"));
}

#[test]
fn year_pages_round_trip_without_committing_and_arrow_labels_survive_rebuilds() {
    let limits = DatePickerConstraints {
        bounds: DateBounds::new(date(1900, 1, 1), date(2120, 12, 31)).unwrap(),
        allowed_date: None,
    };
    let selected = date(2024, 2, 29);
    let mut rt = Runtime::new(Demo {
        picker: DockedDatePickerState::new(Some(selected), selected, limits, &locale()),
        limits,
        year_labels: Some(["上一年", "下一年"]),
        restore: None,
        ..Demo::default()
    })
    .unwrap();
    render(&mut rt);
    render(&mut rt);
    for (action, expected) in [
        (TRIGGER, 2024),
        ("docked-year", 2024),
        ("docked-year-next", 2044),
        ("docked-year-prev", 1972),
        ("docked-year-2024", 2024),
    ] {
        assert!(rt.activate(action).unwrap(), "{action}");
        render(&mut rt);
        let picker = &rt.app().picker;
        assert_eq!(picker.calendar().month().year(), expected, "{action}");
        assert_eq!(picker.committed(), Some(selected));
        assert_eq!(rt.app().commits, 0);
        if picker.mode() == Some(DockedDatePickerMode::Calendar) {
            for (id, name) in [
                ("docked-prev-year", "上一年"),
                ("docked-next-year", "下一年"),
            ] {
                assert_eq!(
                    rt.dom().get(rt.dom().by_id(id).unwrap()).unwrap().name(),
                    name
                );
            }
        } else {
            let key = format!("docked-year-{expected:04}");
            let selected = rt.dom().get(rt.dom().by_id(&key).unwrap()).unwrap();
            assert_eq!(selected.is_selected(), Some(true));
            let focus = if action == "docked-year" {
                key.as_str()
            } else {
                action
            };
            assert_eq!(rt.focused(), Some(focus));
        }
    }
}

#[test]
fn months_outside_partial_year_bounds_are_disabled_in_both_palettes() {
    let limits = DatePickerConstraints {
        bounds: DateBounds::new(date(2024, 2, 1), date(2024, 5, 15)).unwrap(),
        allowed_date: None,
    };
    for forced in [false, true] {
        let mut rt = Runtime::new(Demo {
            picker: DockedDatePickerState::new(
                Some(date(2024, 2, 28)),
                date(2024, 2, 29),
                limits,
                &locale(),
            ),
            limits,
            forced,
            ..Demo::default()
        })
        .unwrap();
        render(&mut rt);
        render(&mut rt);
        for action in [TRIGGER, "docked-month"] {
            assert!(rt.activate(action).unwrap());
            render(&mut rt);
        }
        for month in 1..=12 {
            let key = format!("docked-month-{month:02}");
            let id = rt.dom().by_id(&key).unwrap();
            let enabled = (2..=5).contains(&month);
            assert_eq!(rt.dom().get(id).unwrap().is_disabled(), !enabled);
            if !enabled {
                assert!(rt.accessibility_frame().unwrap().focus_target(id).is_none());
                assert!(
                    matches!(rt.activate(&key), Err(surface_app::AppError::MissingControl(id)) if id == key)
                );
            }
        }
        assert!(rt.activate("docked-month-05").unwrap());
        render(&mut rt);
        assert_eq!(rt.app().picker.calendar().month().month(), 5);
        assert_eq!(rt.app().commits, 0);
    }
}

#[test]
fn a_month_without_available_dates_focuses_the_month_control_at_calendar_limits() {
    for (day, arrow) in [
        (date(1, 1, 1), "docked-prev-year"),
        (date(9999, 12, 31), "docked-next-year"),
    ] {
        let limits = DatePickerConstraints {
            bounds: DateBounds::new(day, day).unwrap(),
            allowed_date: Some(&|_| false),
        };
        let mut rt = Runtime::new(Demo {
            picker: DockedDatePickerState::new(None, day, limits, &locale()),
            limits,
            ..Demo::default()
        })
        .unwrap();
        render(&mut rt);
        render(&mut rt);
        assert!(rt.activate(TRIGGER).unwrap());
        render(&mut rt);
        assert_eq!(rt.focused(), Some("docked-month"));
        let node = rt.dom().get(rt.dom().by_id(arrow).unwrap()).unwrap();
        assert!(node.is_disabled());
        assert_eq!(node.name(), LABELS.choose_year);
        assert_eq!(rt.app().picker.calendar().active(), None);
        assert_eq!(rt.app().picker.committed(), None);
        assert_eq!(rt.app().commits, 0);
    }
}
