use surface::{Color, FontFamily, Node, Rect, Role, TextMeasurer};
use surface_app::{
    AnimationFrame, AnimationUpdate, Application, DisplayContrast, Event, FrameInput,
    HorizontalDrag, InputAnimationUpdate, ModalDismissal, Queue, Runtime, SystemColorPair,
    SystemContrastColors, VerticalDrag, VerticalScroll, View,
};
use surface_material::{
    shape::LayoutDirection, BasicDialogContent, BasicDialogMotion, BasicDialogOptions,
    CarouselControlOptions, CarouselInput, CarouselItem, CarouselKind, CarouselLayout,
    CarouselNavigationOptions, CarouselOptions, CarouselOrientation, CarouselPaginationOptions,
    CarouselState, CivilDate, CivilDateRange, DateBounds, DateInputFormat, DateInputOrder,
    DateInputSeparator, DatePickerConstraints, DatePickerLocale, DateRangeConstraints,
    DateRangeEvent, DateRangeMode, DateRangePairError, DateRangePickerInput, DateRangePickerLabels,
    DateRangePickerOptions, DateRangePickerSession, DateRangePosition, SearchOpenerOptions,
    SearchOverlayContent, SearchOverlayMotion, SearchOverlayOptions, SearchStyle, Theme, Weekday,
    YearMonth,
};

struct FixedMetrics;

impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, font_size: f32, max_width: Option<f32>) -> (f32, f32) {
        let w = text.chars().count() as f32 * font_size * 0.55;
        let capped = max_width.map_or(w, |limit| w.min(limit));
        let lines = max_width
            .filter(|&limit| limit > 0. && w > limit)
            .map_or(1., |limit| (w / limit).ceil());
        (capped, lines * font_size * 1.2)
    }
}

fn forced_colors() -> SystemContrastColors {
    SystemContrastColors::new(
        SystemColorPair {
            background: Color::rgb(0, 0, 0),
            foreground: Color::rgb(255, 255, 255),
        },
        SystemColorPair {
            background: Color::rgb(16, 16, 16),
            foreground: Color::rgb(255, 255, 0),
        },
        SystemColorPair {
            background: Color::rgb(0, 0, 200),
            foreground: Color::rgb(255, 255, 255),
        },
    )
}

fn date(y: u16, m: u8, d: u8) -> CivilDate {
    CivilDate::new(y, m, d).unwrap()
}

fn dp_locale(direction: LayoutDirection) -> DatePickerLocale<'static> {
    DatePickerLocale {
        direction,
        first_weekday: Weekday::Sunday,
        input_format: DateInputFormat {
            order: DateInputOrder::YearMonthDay,
            separator: DateInputSeparator::Slash,
        },
        format_hint: "YYYY/MM/DD",
        weekday_short: ["M", "T", "W", "T", "F", "S", "S"],
        weekday_full: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        month_title: &|month| format!("{:04}-{:02}", month.year(), month.month()),
        date_headline: &|value| value.to_string(),
        date_name: &|value| value.to_string(),
        error_text: &|error| format!("{error:?}"),
    }
}

fn dp_constraints() -> DateRangeConstraints<'static> {
    DateRangeConstraints {
        dates: DatePickerConstraints {
            bounds: DateBounds::new(date(2020, 1, 1), date(2030, 12, 31)).unwrap(),
            allowed_date: None,
        },
        allowed_span: None,
    }
}

// ============================================================================
// 1. date_range_picker.rs + date_range_picker/scroll.rs
// ============================================================================

#[derive(Clone)]
enum RangeAppMsg {
    Input(DateRangePickerInput),
    SetQueue(Queue<RangeAppMsg>),
    Reconcile,
}

struct RangeApp {
    theme: Theme,
    direction: LayoutDirection,
    session: DateRangePickerSession,
    queue: Option<Queue<RangeAppMsg>>,
    viewport: Rect,
    system_colors: bool,
}

impl Application for RangeApp {
    type Message = RangeAppMsg;

    fn update(&mut self, msg: RangeAppMsg) {
        match msg {
            RangeAppMsg::Input(input) => {
                self.session
                    .apply(input, dp_constraints(), &dp_locale(self.direction));
            }
            RangeAppMsg::SetQueue(q) => self.queue = Some(q),
            RangeAppMsg::Reconcile => self.session.reconcile_constraints(dp_constraints()),
        }
    }

    fn animation_frame_with_input(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
    ) -> InputAnimationUpdate {
        let animation = self.session.observe_frame(
            "drp",
            &frame,
            input,
            dp_constraints(),
            &dp_locale(self.direction),
        );
        if let Some(q) = &self.queue {
            self.session.flush_scroll_requests("drp", q);
        }
        InputAnimationUpdate {
            animation,
            suppress_touch_activation: false,
        }
    }

    fn view(&self) -> View<RangeAppMsg> {
        let loc = dp_locale(self.direction);
        let summary = |s: Option<CivilDate>, e: Option<CivilDate>| format!("{s:?}..{e:?}");
        let day_name = |d: CivilDate, pos: DateRangePosition| format!("{d:?}:{pos:?}");
        let pair_error = |err: DateRangePairError| format!("{err:?}");
        let labels = DateRangePickerLabels {
            title: "Select dates",
            start: "Start",
            end: "End",
            edit_mode: "Input",
            calendar_mode: "Calendar",
            save: "Save",
            close: "Close",
            previous_month: "Prev",
            next_month: "Next",
            calendar: "Calendar",
            summary: &summary,
            day_name: &day_name,
            pair_error: &pair_error,
        };
        let opts = DateRangePickerOptions {
            id: "drp",
            today: date(2024, 6, 15),
            constraints: dp_constraints(),
            locale: &loc,
            labels: &labels,
            viewport: self.viewport,
            restore_focus_to: None,
        };
        if self.system_colors {
            return self.theme.date_range_picker_with_system_colors(
                opts,
                &self.session,
                RangeAppMsg::Input,
                forced_colors(),
            );
        }
        self.theme
            .date_range_picker(opts, &self.session, RangeAppMsg::Input)
    }
}

#[test]
fn date_range_picker_scroll_prefetch_drag_browse_rtl_and_input_mode() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let loc = dp_locale(direction);
        let session = DateRangePickerSession::new(
            Some(CivilDateRange::new(date(2024, 6, 10), date(2024, 6, 18)).unwrap()),
            date(2024, 6, 15),
            dp_constraints(),
            &loc,
            DateRangeMode::Calendar,
        );
        let mut rt = Runtime::new(RangeApp {
            theme: Theme::light(),
            direction,
            session,
            queue: None,
            viewport: Rect::new(0., 0., 360., 560.),
            system_colors: false,
        })
        .unwrap();
        let q = rt.queue();
        rt.apply(RangeAppMsg::SetQueue(q)).unwrap();

        rt.set_time(0.);
        rt.render(360., 560., &mut FixedMetrics).unwrap();
        rt.set_time(16.);
        rt.render(360., 560., &mut FixedMetrics).unwrap();

        assert_eq!(rt.app().session.mounted_months().len(), 3);

        // Wheel scroll down to prefetch later months and roll anchor.
        for step in 0..4 {
            rt.apply(RangeAppMsg::Input(DateRangePickerInput::Wheel(
                VerticalScroll {
                    delta: 500.,
                    offset: 500.,
                    max_offset: 500.,
                },
            )))
            .unwrap();
            rt.dispatch(Event::Scroll {
                x: 180.,
                y: 300.,
                delta_x: 0.,
                delta_y: 400.,
            })
            .unwrap();
            rt.set_time(32. + step as f64 * 16.);
            rt.render(360., 560., &mut FixedMetrics).unwrap();
        }
        assert!(rt.app().session.mounted_months().len() >= 3);

        // Wheel scroll up to prefetch earlier months.
        for step in 0..4 {
            rt.dispatch(Event::Scroll {
                x: 180.,
                y: 300.,
                delta_x: 0.,
                delta_y: -800.,
            })
            .unwrap();
            rt.apply(RangeAppMsg::Input(DateRangePickerInput::Wheel(
                VerticalScroll {
                    delta: -500.,
                    offset: 0.,
                    max_offset: 500.,
                },
            )))
            .unwrap();
            rt.set_time(120. + step as f64 * 16.);
            rt.render(360., 560., &mut FixedMetrics).unwrap();
        }

        // Vertical and horizontal drag move/end/cancel paths.
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::VerticalDrag(
            VerticalDrag::Move { delta_y: -40. },
        )))
        .unwrap();
        rt.set_time(200.);
        rt.render(360., 560., &mut FixedMetrics).unwrap();
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::VerticalDrag(
            VerticalDrag::End {
                delta_y: -60.,
                velocity_y: 0.,
            },
        )))
        .unwrap();
        rt.set_time(216.);
        rt.render(360., 560., &mut FixedMetrics).unwrap();
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::VerticalDrag(
            VerticalDrag::Cancel,
        )))
        .unwrap();

        rt.apply(RangeAppMsg::Input(DateRangePickerInput::HorizontalDrag(
            HorizontalDrag::Move { delta_x: -20. },
        )))
        .unwrap();
        rt.set_time(232.);
        rt.render(360., 560., &mut FixedMetrics).unwrap();
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::HorizontalDrag(
            HorizontalDrag::End {
                delta_x: -20.,
                velocity_x: 0.,
            },
        )))
        .unwrap();
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::HorizontalDrag(
            HorizontalDrag::Cancel,
        )))
        .unwrap();

        // Browse to a distant month (resets mounted window) + switch to Input mode + observe_editor.
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::Date(
            DateRangeEvent::BrowseTo(YearMonth::new(2025, 3).unwrap()),
        )))
        .unwrap();
        rt.set_time(260.);
        rt.render(360., 560., &mut FixedMetrics).unwrap();
        assert!(rt
            .app()
            .session
            .mounted_months()
            .contains(&YearMonth::new(2025, 3).unwrap()));

        rt.apply(RangeAppMsg::Input(DateRangePickerInput::Date(
            DateRangeEvent::SetMode(DateRangeMode::Input),
        )))
        .unwrap();
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::VerticalDrag(
            VerticalDrag::Move { delta_y: -15. },
        )))
        .unwrap();
        rt.set_time(280.);
        rt.render(360., 560., &mut FixedMetrics).unwrap();

        rt.apply(RangeAppMsg::Reconcile).unwrap();
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::Date(
            DateRangeEvent::SetMode(DateRangeMode::Calendar),
        )))
        .unwrap();
        rt.set_time(300.);
        rt.render(360., 560., &mut FixedMetrics).unwrap();
    }
}

// ============================================================================
// 2. search_overlay.rs + search_motion.rs
// ============================================================================

#[derive(Clone)]
enum SoMsg {
    Open,
    Close,
    Clear,
    Submit,
    Query(String),
}

struct SoApp {
    theme: Theme,
    style: SearchStyle,
    rtl: bool,
    open: bool,
    query: String,
    contrast: DisplayContrast,
    motion: SearchOverlayMotion,
}

impl SoApp {
    fn options(&self) -> SearchOverlayOptions<'_> {
        SearchOverlayOptions {
            id: "so",
            open: self.open,
            title: "Search",
            input_label: "Search",
            placeholder: Some("Search items"),
            results_label: "Results",
            back_label: "Back",
            clear_label: "Clear",
            query: &self.query,
            style: self.style,
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            viewport: Rect::new(0., 0., 800., 600.),
            anchor: Some(Rect::new(40., 24., 400., 56.)),
            preferred_docked_height: Some(360.),
            restore_focus_to: Some("so-open"),
            results_status: Some("2 results"),
        }
    }
}

impl Application for SoApp {
    type Message = SoMsg;

    fn update(&mut self, msg: SoMsg) {
        match msg {
            SoMsg::Open => self.open = true,
            SoMsg::Close => self.open = false,
            SoMsg::Clear => self.query.clear(),
            SoMsg::Submit => {}
            SoMsg::Query(q) => self.query = q,
        }
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        let target = self.options().motion_target();
        self.motion.advance(&frame, target)
    }

    fn view(&self) -> View<SoMsg> {
        let opener = self.theme.search_overlay_opener(
            SearchOpenerOptions {
                id: "so-open",
                label: "Search",
                query: &self.query,
                allocation_width: 400.,
                style: self.style,
                direction: if self.rtl {
                    LayoutDirection::RightToLeft
                } else {
                    LayoutDirection::LeftToRight
                },
                expanded: self.open,
            },
            SoMsg::Open,
            self.contrast,
        );
        let overlay = self.theme.search_overlay_with_motion_and_display_contrast(
            self.options(),
            SearchOverlayContent {
                results: View::new(Node::new(Role::Group, "List")),
                first_result: None,
                on_submit: SoMsg::Submit,
                on_clear: SoMsg::Clear,
                on_close: SoMsg::Close,
            },
            SoMsg::Query,
            &self.motion,
            self.contrast,
        );
        View::new(Node::new(Role::Window, "SO")).children(std::iter::once(opener).chain(overlay))
    }
}

#[test]
fn search_overlay_opener_and_motion_contained_divided_forced_and_closing() {
    for (style, rtl, contrast) in [
        (SearchStyle::Contained, false, DisplayContrast::Normal),
        (
            SearchStyle::Divided,
            true,
            DisplayContrast::Forced(forced_colors()),
        ),
    ] {
        let mut rt = Runtime::new(SoApp {
            theme: Theme::light(),
            style,
            rtl,
            open: false,
            query: "rust".into(),
            contrast,
            motion: SearchOverlayMotion::new(false),
        })
        .unwrap();
        rt.set_time(0.);
        rt.render_extended(800., 600., &mut FixedMetrics).unwrap();
        assert!(!rt.app().motion.is_animating());

        rt.apply(SoMsg::Open).unwrap();
        rt.set_time(16.);
        rt.render_extended(800., 600., &mut FixedMetrics).unwrap();
        rt.set_time(60.);
        rt.render_extended(800., 600., &mut FixedMetrics).unwrap();
        assert!(rt.app().motion.progress() > 0.);

        rt.apply(SoMsg::Close).unwrap();
        rt.set_time(80.);
        rt.render_extended(800., 600., &mut FixedMetrics).unwrap();
        rt.set_time(1200.);
        rt.render_extended(800., 600., &mut FixedMetrics).unwrap();
    }
}

// ============================================================================
// 3. basic_dialog.rs (icon, alert, motion, supporting font + motion, invalid)
// ============================================================================

struct DialogMotionApp {
    theme: Theme,
    open: bool,
    contrast: DisplayContrast,
    motion: BasicDialogMotion,
}

impl Application for DialogMotionApp {
    type Message = bool;

    fn update(&mut self, open: bool) {
        self.open = open;
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        self.motion.advance(&frame, self.open)
    }

    fn view(&self) -> View<bool> {
        let opts = BasicDialogOptions {
            id: "bd",
            label: "Confirm",
            heading: Some("Delete item?"),
            supporting: Some("This cannot be undone."),
            icon: Some("!"),
            window_size: (400., 500.),
            preferred_width: 320.,
            direction: LayoutDirection::RightToLeft,
            dismissal: ModalDismissal::EscapeOrOutside,
            alert: true,
            initial_focus: Some("bd-confirm"),
            restore_focus_to: None,
        };
        let content = BasicDialogContent {
            extra: vec![],
            confirm: ("Delete", false),
            cancel: Some(("Cancel", false)),
            on_dismiss: false,
        };
        let mono = FontFamily::Named("Monospace".into());
        let modal = self
            .theme
            .basic_dialog_with_supporting_font_motion_and_display_contrast(
                opts,
                content,
                &mono,
                self.open,
                &self.motion,
                self.contrast,
            );
        View::new(Node::new(Role::Window, "BD")).children(modal)
    }
}

#[test]
fn basic_dialog_icon_alert_motion_retire_and_invalid_dimensions() {
    let theme = Theme::light();
    let bad = BasicDialogOptions {
        id: "bd",
        label: "Bad",
        heading: None,
        supporting: None,
        icon: None,
        window_size: (0., 500.),
        preferred_width: 300.,
        direction: LayoutDirection::LeftToRight,
        dismissal: ModalDismissal::EscapeOrOutside,
        alert: false,
        initial_focus: None,
        restore_focus_to: None,
    };
    assert!(theme
        .basic_dialog(
            bad,
            BasicDialogContent {
                extra: vec![],
                confirm: ("OK", ()),
                cancel: None,
                on_dismiss: (),
            },
        )
        .is_none());

    for contrast in [
        DisplayContrast::Normal,
        DisplayContrast::Forced(forced_colors()),
    ] {
        let mut rt = Runtime::new(DialogMotionApp {
            theme: Theme::dark(),
            open: true,
            contrast,
            motion: BasicDialogMotion::new(true),
        })
        .unwrap();
        rt.set_time(0.);
        rt.render_extended(400., 500., &mut FixedMetrics).unwrap();
        assert!(rt.dom().by_id("bd-icon").is_some());
        assert!(rt.dom().by_id("bd-supporting").is_some());

        rt.apply(false).unwrap();
        rt.set_time(30.);
        rt.render_extended(400., 500., &mut FixedMetrics).unwrap();
        assert!(rt.dom().by_id("bd").is_some()); // retiring fade
        rt.set_time(1000.);
        rt.render_extended(400., 500., &mut FixedMetrics).unwrap();
    }
}

// ============================================================================
// 4. carousel.rs (pagination, controls, navigation, forced contrast)
// ============================================================================

#[test]
fn carousel_pagination_controls_and_navigation_normal_and_forced() {
    let theme = Theme::light();
    let hero_opts = CarouselOptions {
        id: "car",
        name: "Gallery",
        kind: CarouselKind::HeroStart,
        orientation: CarouselOrientation::Horizontal,
        direction: LayoutDirection::LeftToRight,
        viewport: (600., 240.),
        preferred_item_extent: 280.,
        reduced_motion: false,
    };
    let layout = CarouselLayout::new(hero_opts, &[1.; 4]);
    let state = CarouselState::default();
    let make_items = || {
        (0..4)
            .map(|i| CarouselItem {
                id: format!("ci-{i}"),
                label: format!("Slide {i}"),
                aspect_ratio: 1.,
                content: View::new(Node::new(Role::Group, "")),
                on_activate: (),
                disabled: false,
            })
            .collect::<Vec<_>>()
    };

    for contrast in [
        DisplayContrast::Normal,
        DisplayContrast::Forced(forced_colors()),
    ] {
        let items = make_items();
        let pag = theme.carousel_pagination_with_display_contrast(
            &layout,
            &state,
            &items,
            CarouselPaginationOptions {
                id: "cp",
                label: "Slides",
            },
            contrast,
            |_: CarouselInput| (),
        );
        assert!(pag.is_some());

        let _view = theme.carousel_with_navigation(
            hero_opts,
            &layout,
            &state,
            items,
            CarouselNavigationOptions {
                controls: Some(CarouselControlOptions {
                    previous_id: "car-prev",
                    previous_label: "Previous",
                    next_id: "car-next",
                    next_label: "Next",
                }),
                focus_above: None,
                focus_below: None,
                contrast,
            },
            |_: CarouselInput| (),
        );
    }

    let mb_opts = CarouselOptions {
        kind: CarouselKind::MultiBrowse,
        ..hero_opts
    };
    let mb = CarouselLayout::new(mb_opts, &[1.; 4]);
    assert!(theme
        .carousel_pagination(
            &mb,
            &state,
            &make_items(),
            CarouselPaginationOptions {
                id: "cp2",
                label: "Slides",
            },
            |_: CarouselInput| (),
        )
        .is_none());
}

fn range_runtime(
    mode: DateRangeMode,
    direction: LayoutDirection,
    size: (f32, f32),
    system_colors: bool,
) -> Runtime<RangeApp> {
    let session = DateRangePickerSession::new(
        None,
        date(2024, 6, 15),
        dp_constraints(),
        &dp_locale(direction),
        mode,
    );
    let mut runtime = Runtime::new(RangeApp {
        theme: Theme::light(),
        session,
        queue: None,
        direction,
        viewport: Rect::new(0., 0., size.0, size.1),
        system_colors,
    })
    .unwrap();
    runtime
        .apply(RangeAppMsg::SetQueue(runtime.queue()))
        .unwrap();
    draw_range(&mut runtime);
    runtime
}

fn draw_range(runtime: &mut Runtime<RangeApp>) {
    let size = runtime.app().viewport;
    // observe_frame sees the preceding layout. A roll can request another
    // layout and a measured correction before the new viewport is stable.
    for pass in 0..8 {
        runtime
            .render(size.width, size.height, &mut FixedMetrics)
            .unwrap();
        if pass > 0 && !runtime.needs_frame() {
            return;
        }
    }
    panic!("the range picker kept requesting frames");
}

#[test]
fn scrolling_the_calendar_rolls_the_month_window_and_preserves_the_draft() {
    use surface_app::ScrollTarget;
    use surface_material::DateRangeEndpoint::Start;
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut runtime = range_runtime(DateRangeMode::Calendar, direction, (360., 560.), false);
        runtime
            .apply(RangeAppMsg::Input(DateRangePickerInput::Date(
                DateRangeEvent::SelectDay(date(2024, 6, 12)),
            )))
            .unwrap();
        draw_range(&mut runtime);
        let draft = runtime.app().session.state().raw_input(Start).to_owned();
        assert!(!draft.is_empty());
        for target in [ScrollTarget::Bottom, ScrollTarget::Top] {
            for _ in 0..4 {
                let before = runtime.app().session.mounted_months().to_vec();
                assert!(runtime.scroll_to("drp-body", target));
                draw_range(&mut runtime);
                let after = runtime.app().session.mounted_months();
                assert_eq!(after.len(), (before.len() + 1).min(5));
                if matches!(target, ScrollTarget::Bottom) {
                    assert!(after.last() > before.last());
                } else {
                    assert!(after.first() < before.first());
                }
                assert!(after
                    .windows(2)
                    .all(|pair| pair[0].step(1) == Some(pair[1])));
                assert!(after.contains(&runtime.app().session.state().month()));
                assert_eq!(runtime.app().session.state().raw_input(Start), draft);
            }
        }
    }
}

#[test]
fn calendar_drags_use_the_original_position_and_stop_at_the_visible_edges() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut runtime = range_runtime(DateRangeMode::Calendar, direction, (232., 400.), false);
        let metrics = |rt: &Runtime<RangeApp>| rt.scroll_metrics("drp-body").unwrap();
        let start = metrics(&runtime);
        assert!(start.content.0 > start.viewport.0);
        // Initial focus reveals the active day, which need not be at the logical start.
        let dx = if start.offset.0 >= 30. { 30. } else { -30. };
        for input in [
            HorizontalDrag::Move { delta_x: dx / 2. },
            HorizontalDrag::End {
                delta_x: dx,
                velocity_x: 0.,
            },
        ] {
            runtime
                .apply(RangeAppMsg::Input(DateRangePickerInput::HorizontalDrag(
                    input,
                )))
                .unwrap();
            draw_range(&mut runtime);
        }
        let after = metrics(&runtime);
        assert!(
            (after.offset.0 - (start.offset.0 - dx)).abs() <= 0.5,
            "{start:?} -> {after:?}"
        );
        for input in [
            VerticalDrag::Move { delta_y: -24. },
            VerticalDrag::End {
                delta_y: -36.,
                velocity_y: 0.,
            },
        ] {
            runtime
                .apply(RangeAppMsg::Input(DateRangePickerInput::VerticalDrag(
                    input,
                )))
                .unwrap();
            draw_range(&mut runtime);
        }
        let end = metrics(&runtime);
        assert!((end.offset.1 - after.offset.1 - 36.).abs() <= 0.5);
        assert_eq!(end.offset.0, after.offset.0);
        for (delta_x, expected) in [(2000., 0.), (-2000., start.content.0 - start.viewport.0)] {
            runtime
                .apply(RangeAppMsg::Input(DateRangePickerInput::HorizontalDrag(
                    HorizontalDrag::End {
                        delta_x,
                        velocity_x: 0.,
                    },
                )))
                .unwrap();
            draw_range(&mut runtime);
            assert_eq!(metrics(&runtime).offset.0, expected);
        }
    }
}

#[test]
fn keyboard_navigation_mounts_distant_dates_and_browsing_keeps_adjacent_months() {
    use surface_material::{DatePickerStep, StepDirection};
    let locale = dp_locale(LayoutDirection::LeftToRight);
    let mut session = DateRangePickerSession::new(
        None,
        date(2024, 6, 15),
        dp_constraints(),
        &locale,
        DateRangeMode::Calendar,
    );
    let initial = session.mounted_months().to_vec();
    let july = date(2024, 7, 1);
    session.apply(
        DateRangePickerInput::Date(DateRangeEvent::BrowseTo(july.year_month())),
        dp_constraints(),
        &locale,
    );
    assert_eq!(session.mounted_months(), initial);
    for (from, step, target) in [
        (
            july,
            DatePickerStep::Day(StepDirection::Forward),
            date(2024, 7, 2),
        ),
        (
            date(2024, 7, 2),
            DatePickerStep::Year(StepDirection::Forward),
            date(2025, 7, 2),
        ),
    ] {
        session.apply(
            DateRangePickerInput::Date(DateRangeEvent::NavigateFrom(from, step)),
            dp_constraints(),
            &locale,
        );
        assert_eq!(session.state().active(), Some(target));
        assert!(session.mounted_months().contains(&target.year_month()));
    }
}

#[test]
fn range_input_rebuilds_from_the_typed_draft_in_compact_and_wide_layouts() {
    use surface_material::DateRangeEndpoint::Start;
    for (width, height, forced) in [(360., 260., false), (800., 700., true), (800., 700., false)] {
        let mut runtime = range_runtime(
            DateRangeMode::Input,
            LayoutDirection::LeftToRight,
            (width, height),
            forced,
        );
        assert_eq!(runtime.focused(), Some("drp-start-input"));
        runtime.dispatch(Event::Text("2024/06/10".into())).unwrap();
        draw_range(&mut runtime);
        assert_eq!(runtime.app().session.state().raw_input(Start), "2024/06/10");
        let panel = runtime.dom().by_id("drp").unwrap();
        let bounds = runtime.computed().unwrap().nodes[panel.index()].bounds;
        assert_eq!(bounds.width, if width >= 600. { 328. } else { width });
        runtime
            .apply(RangeAppMsg::Input(DateRangePickerInput::VerticalDrag(
                VerticalDrag::Move { delta_y: -20. },
            )))
            .unwrap();
        draw_range(&mut runtime);
        assert_eq!(runtime.app().session.state().raw_input(Start), "2024/06/10");
    }
}

#[test]
fn empty_search_openers_keep_the_hint_and_use_the_host_ink_in_forced_colors() {
    for contrast in [
        DisplayContrast::Normal,
        DisplayContrast::Forced(forced_colors()),
    ] {
        let mut rt = Runtime::new(SoApp {
            theme: Theme::light(),
            style: SearchStyle::Divided,
            rtl: true,
            open: false,
            query: String::new(),
            contrast,
            motion: SearchOverlayMotion::default(),
        })
        .unwrap();
        rt.render_extended(800., 600., &mut FixedMetrics).unwrap();
        let node = |id| rt.dom().get(rt.dom().by_id(id).unwrap()).unwrap();
        assert_eq!(node("so-open").name(), "Search");
        let label = node("so-open-label");
        assert_eq!(label.text_value(), Some("Search"));
        let expected = match contrast {
            DisplayContrast::Forced(colors) => colors.button.foreground,
            _ => rt.app().theme.colors.on_surface_variant,
        };
        assert_eq!(label.style().foreground, expected);
        rt.activate("so-open").unwrap();
        assert!(rt.app().open);
        assert!(rt.app().query.is_empty());
    }
}

#[test]
fn search_skips_travel_from_missing_clipped_or_unusable_anchors() {
    let app = SoApp {
        theme: Theme::dark(),
        style: SearchStyle::Divided,
        rtl: false,
        open: true,
        query: String::new(),
        contrast: DisplayContrast::Normal,
        motion: SearchOverlayMotion::new(false),
    };
    let dom = surface::MicroDom::new(Node::new(Role::Window, ""));
    let frame = AnimationFrame {
        dom: &dom,
        layout: None,
        reduced_motion: false,
        now_ms: Some(0.),
    };
    for anchor in [
        None,
        Some(Rect::new(12., 12., 135., 56.)),
        Some(Rect::new(12., 12., 400., 47.)),
        Some(Rect::new(-1., 0., 400., 56.)),
        Some(Rect::new(0., -1., 400., 56.)),
        Some(Rect::new(401., 0., 400., 56.)),
        Some(Rect::new(0., 545., 400., 56.)),
    ] {
        let opts = SearchOverlayOptions {
            anchor,
            ..app.options()
        };
        let mut motion = SearchOverlayMotion::default();
        let update = motion.advance(&frame, opts.motion_target());
        assert_eq!(motion.progress(), 1., "{anchor:?}");
        assert!(!update.request_next);
        for open in [true, false] {
            let view = app.theme.search_overlay_with_motion(
                SearchOverlayOptions { open, ..opts },
                SearchOverlayContent {
                    results: View::new(Node::new(Role::List, "Results")),
                    first_result: None,
                    on_submit: SoMsg::Submit,
                    on_clear: SoMsg::Clear,
                    on_close: SoMsg::Close,
                },
                SoMsg::Query,
                &motion,
            );
            assert_eq!(view.is_some(), open);
        }
    }
}

fn drag_range(runtime: &mut Runtime<RangeApp>, start_ms: f64, dx: f32, dy: f32) {
    let id = runtime.dom().by_id("drp-body").unwrap();
    let area = runtime.computed().unwrap().nodes[id.index()].bounds;
    let x = area.x + area.width / 2.;
    let y = area.y + area.height / 2.;
    let draw = |runtime: &mut Runtime<RangeApp>| {
        let size = runtime.app().viewport;
        runtime
            .render(size.width, size.height, &mut FixedMetrics)
            .unwrap();
    };
    for (time, event) in [
        (0., Event::PointerDown { x, y }),
        (
            24.,
            Event::PointerMove {
                x: x + dx / 2.,
                y: y + dy / 2.,
            },
        ),
        (
            48.,
            Event::PointerMove {
                x: x + dx,
                y: y + dy,
            },
        ),
        (
            84.,
            Event::PointerUp {
                x: x + dx,
                y: y + dy,
            },
        ),
    ] {
        runtime.set_time(start_ms + time);
        runtime.dispatch_touch(event).unwrap();
        draw(runtime);
    }
    for frame in 1..=40 {
        if !runtime.needs_frame() {
            return;
        }
        runtime.set_time(start_ms + 84. + f64::from(frame) * 16.);
        draw(runtime);
    }
    panic!("range picker did not settle after releasing the drag");
}

#[test]
fn range_calendar_routes_real_drags_without_selecting_days() {
    use surface_material::DateRangeEndpoint::{End, Start};
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut rt = range_runtime(DateRangeMode::Calendar, direction, (232., 480.), false);
        let before = rt.scroll_metrics("drp-body").unwrap();
        let dx = if before.offset.0 >= 36. { 36. } else { -36. };
        drag_range(&mut rt, 0., dx, 0.);
        let horizontal = rt.scroll_metrics("drp-body").unwrap();
        assert!(
            (horizontal.offset.0 - (before.offset.0 - dx)).abs() <= 0.5,
            "{before:?} -> {horizontal:?}"
        );
        assert_eq!(horizontal.offset.1, before.offset.1);
        drag_range(&mut rt, 800., 0., -36.);
        let vertical = rt.scroll_metrics("drp-body").unwrap();
        assert_eq!(horizontal.offset.0, vertical.offset.0);
        assert!(
            (vertical.offset.1 - horizontal.offset.1 - 36.).abs() <= 0.5,
            "{horizontal:?} -> {vertical:?}"
        );
        let state = rt.app().session.state();
        assert_eq!(state.raw_input(Start), "");
        assert_eq!(state.raw_input(End), "");
    }
}

#[test]
fn range_calendar_routes_a_wheel_at_the_edge_to_the_next_month() {
    let mut rt = range_runtime(
        DateRangeMode::Calendar,
        LayoutDirection::LeftToRight,
        (360., 560.),
        false,
    );
    let id = rt.dom().by_id("drp-body").unwrap();
    let bounds = rt.computed().unwrap().nodes[id.index()].bounds;
    let first = *rt.app().session.mounted_months().last().unwrap();
    for _ in 0..3 {
        assert!(rt
            .dispatch(Event::Scroll {
                x: bounds.x + 80.,
                y: bounds.y + 80.,
                delta_x: 0.,
                delta_y: 460.
            })
            .unwrap());
        draw_range(&mut rt);
    }
    let months = rt.app().session.mounted_months();
    assert!(months.last().unwrap() > &first);
    assert!(months.contains(&rt.app().session.state().month()));
}

#[test]
fn range_inputs_scroll_with_touch_without_changing_the_date() {
    use surface_material::DateRangeEndpoint::Start;
    let mut rt = range_runtime(
        DateRangeMode::Input,
        LayoutDirection::LeftToRight,
        (265., 300.),
        false,
    );
    rt.apply(RangeAppMsg::Input(DateRangePickerInput::Date(
        DateRangeEvent::Edit(Start, "2024/06/".into()),
    )))
    .unwrap();
    draw_range(&mut rt);
    let before = rt.scroll_metrics("drp-body").unwrap();
    assert!(before.content.1 > before.viewport.1);
    drag_range(&mut rt, 0., 0., -32.);
    let after = rt.scroll_metrics("drp-body").unwrap();
    assert!(after.offset.1 > before.offset.1, "{before:?} -> {after:?}");
    assert_eq!(rt.app().session.state().raw_input(Start), "2024/06/");
}

#[test]
fn keyboard_navigation_at_the_range_limit_moves_focus_without_picking_dates() {
    use surface_app::EditKey;
    use surface_material::DateRangeEndpoint::{End, Start};
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut rt = range_runtime(DateRangeMode::Calendar, direction, (360., 560.), false);
        let first = date(2020, 1, 1);
        rt.apply(RangeAppMsg::Input(DateRangePickerInput::Date(
            DateRangeEvent::BrowseTo(first.year_month()),
        )))
        .unwrap();
        draw_range(&mut rt);
        rt.queue().focus("drp-day-2020-01-01");
        draw_range(&mut rt);
        assert_eq!(rt.focused(), Some("drp-day-2020-01-01"));
        let next = if direction == LayoutDirection::RightToLeft {
            EditKey::Left
        } else {
            EditKey::Right
        };
        for (key, extend, expected) in [
            (EditKey::PageUp, true, "drp-day-2020-01-01"),
            (next, false, "drp-day-2020-01-02"),
            (EditKey::PageDown, true, "drp-day-2021-01-02"),
        ] {
            assert!(rt
                .dispatch(Event::Edit {
                    key,
                    extend,
                    by_word: false
                })
                .unwrap());
            draw_range(&mut rt);
            assert_eq!(rt.focused(), Some(expected));
            let state = rt.app().session.state();
            assert_eq!(state.raw_input(Start), "");
            assert_eq!(state.raw_input(End), "");
        }
    }
}
