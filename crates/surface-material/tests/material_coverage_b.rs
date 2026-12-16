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
            viewport: Rect::new(0., 0., 360., 560.),
            restore_focus_to: None,
        };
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
