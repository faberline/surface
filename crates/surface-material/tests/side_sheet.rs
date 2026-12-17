use surface::{Color, Insets, Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    AccessibilityScrollDirection, AnimationFrame, AnimationUpdate, Application, DisplayContrast,
    Event, HorizontalDrag, Runtime, View,
};
use surface_material::{
    shape::{self, LayoutDirection},
    Elevation, SideSheetContent, SideSheetEdge, SideSheetMotion, SideSheetOptions,
    SideSheetPresentation, SideSheetStyle, Theme,
};

const TITLE: &str = "篩選與顯示選項";
const CALLER_ARTWORK_IDS: [&str; 3] = ["sheet-close-face", "sheet-close-icon", "sheet-close-focus"];

#[derive(Clone, Copy)]
enum Message {
    Open,
    Drag(HorizontalDrag, f32),
    Dismiss,
    Main,
    Covered,
    HideTemporary,
    OpenNested,
    DismissNested,
}

struct Sheet {
    theme: Theme,
    presentation: SideSheetPresentation,
    style: SideSheetStyle,
    edge: SideSheetEdge,
    direction: LayoutDirection,
    scale: f32,
    open: bool,
    temporary: bool,
    nested: bool,
    motion: Option<SideSheetMotion>,
    contrast: DisplayContrast,
    travel: Option<f32>,
    swipes: usize,
    main_clicks: usize,
    covered_clicks: usize,
}

impl Sheet {
    fn new(presentation: SideSheetPresentation) -> Self {
        Self {
            theme: Theme::light(),
            presentation,
            style: SideSheetStyle::Docked,
            edge: SideSheetEdge::End,
            direction: LayoutDirection::LeftToRight,
            scale: 1.,
            open: false,
            temporary: true,
            nested: false,
            motion: None,
            contrast: DisplayContrast::Normal,
            travel: None,
            swipes: 0,
            main_clicks: 0,
            covered_clicks: 0,
        }
    }
}

impl Application for Sheet {
    type Message = Message;

    fn text_scale(&self) -> f32 {
        self.scale
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            Message::Open => {
                self.open = true;
                self.temporary = true;
            }
            Message::Dismiss => self.open = false,
            Message::Main => self.main_clicks += 1,
            Message::Covered => self.covered_clicks += 1,
            Message::HideTemporary => self.temporary = false,
            Message::OpenNested => self.nested = true,
            Message::DismissNested => self.nested = false,
            Message::Drag(event, travel) => {
                self.travel = Some(travel);
                self.motion
                    .as_mut()
                    .unwrap()
                    .apply(event, travel, self.edge, self.direction);
            }
        }
        if let Some(track) = &mut self.motion {
            track.set_open(self.open);
        }
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        let Some(track) = &mut self.motion else {
            return AnimationUpdate::default();
        };
        let (update, commit) = track.advance(frame.now_ms, frame.reduced_motion);
        if let Some(open) = commit {
            self.open = open;
            self.swipes += 1;
        }
        update
    }

    fn view(&self) -> View<Self::Message> {
        let button = |id, label, style| {
            View::new(Node::new(Role::Button, label).id(id).styled(style)).accessible_activation()
        };
        let button_style = || Style::column().height(Length::Px(48.));
        let body = View::new(
            Node::new(Role::Group, "Main").styled(Style::column().height(Length::Percent(1.))),
        )
        .children([
            button("opener", "Filter", button_style().width(Length::Px(100.)))
                .disclosure_expanded(self.open)
                .on_press(Message::Open),
            button(
                "main-action",
                "Refresh",
                button_style().width(Length::Px(100.)),
            )
            .on_press(Message::Main),
            button(
                "covered-action",
                "Covered action",
                button_style().width(Length::Px(80.)).absolute(Insets {
                    right: Length::Px(8.),
                    bottom: Length::Px(8.),
                    ..Insets::default()
                }),
            )
            .on_press(Message::Covered),
        ]);
        let nested = self.nested.then(|| {
            View::new(
                Node::new(Role::Dialog, "Confirm")
                    .id("nested")
                    .styled(Style::column().fixed(Insets::all(100.))),
            )
            .children([
                button("nested-close", "Cancel confirmation", button_style())
                    .on_press(Message::DismissNested),
            ])
            .modal_overlay(Message::DismissNested)
        });
        let panel = View::new(Node::new(Role::Group, "")).children(
            [
                View::new(Node::new(Role::Group, "")).children(
                    [
                        button("inner-action", "Apply filter", button_style())
                            .on_press(Message::Dismiss),
                        button("custom-fallback", "Apply and refresh", button_style())
                            .restore_focus_on_removal("main-action")
                            .on_press(Message::Dismiss),
                        button("nested-opener", "Confirm", button_style())
                            .on_press(Message::OpenNested),
                    ]
                    .into_iter()
                    .chain(self.temporary.then(|| {
                        button("temporary", "Remove filter", button_style())
                            .restore_focus_on_removal("nested-opener")
                            .on_press(Message::HideTemporary)
                    })),
                ),
                View::new(
                    Node::new(Role::Group, "").styled(Style::column().height(Length::Px(850.))),
                ),
                button("last-action", "Last action", button_style()).on_press(Message::Dismiss),
            ]
            .into_iter()
            .chain(nested)
            .chain(
                CALLER_ARTWORK_IDS
                    .map(|id| View::new(Node::new(Role::Group, "Caller-owned artwork").id(id))),
            ),
        );
        let opts = SideSheetOptions {
            id: "sheet",
            title: TITLE,
            close_label: if self.motion.is_some() {
                "  "
            } else {
                "Close filters"
            },
            restore_focus_to: "opener",
            presentation: self.presentation,
            style: self.style,
            edge: self.edge,
            direction: self.direction,
        };
        let content = SideSheetContent {
            body,
            panel,
            on_dismiss: Message::Dismiss,
        };
        let sheet = match (&self.motion, self.contrast) {
            (None, _) => self.theme.side_sheet(opts, self.open, content),
            (Some(track), DisplayContrast::Normal) => {
                self.theme
                    .side_sheet_with_motion(opts, self.open, track, content, Message::Drag)
            }
            (Some(track), contrast) => self.theme.side_sheet_with_motion_and_display_contrast(
                opts,
                self.open,
                track,
                content,
                contrast,
                Message::Drag,
            ),
        };
        View::new(Node::new(Role::Window, "Workspace")).children([sheet])
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, limit: Option<f32>) -> (f32, f32) {
        let width = text.chars().count() as f32 * size;
        let measured = limit.unwrap_or(width).max(1.);
        (
            width.min(measured),
            size * 1.3 * (width / measured).ceil().max(1.),
        )
    }
}

fn render(runtime: &mut Runtime<Sheet>, width: f32, height: f32) {
    runtime.render(width, height, &mut Metrics).unwrap();
}

fn bounds(runtime: &Runtime<Sheet>, id: &str) -> Rect {
    runtime.computed().unwrap().nodes[runtime.dom().by_id(id).unwrap().index()].bounds
}

fn press(runtime: &mut Runtime<Sheet>, x: f32, y: f32) {
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
}

fn click(runtime: &mut Runtime<Sheet>, id: &str) {
    let rect = bounds(runtime, id);
    press(runtime, rect.x + rect.width / 2., rect.y + rect.height / 2.);
}

#[test]
fn all_presentations_and_styles_match_their_geometry_and_tokens() {
    for theme in [Theme::light(), Theme::dark()] {
        for presentation in [
            SideSheetPresentation::StandardOverlay,
            SideSheetPresentation::StandardCoplanar,
            SideSheetPresentation::Modal,
        ] {
            for style in [SideSheetStyle::Docked, SideSheetStyle::Detached] {
                for (edge, direction, left) in [
                    (SideSheetEdge::Start, LayoutDirection::LeftToRight, true),
                    (SideSheetEdge::End, LayoutDirection::LeftToRight, false),
                    (SideSheetEdge::Start, LayoutDirection::RightToLeft, false),
                    (SideSheetEdge::End, LayoutDirection::RightToLeft, true),
                ] {
                    let mut app = Sheet::new(presentation);
                    app.theme = theme;
                    app.edge = edge;
                    app.direction = direction;
                    app.style = style;
                    app.open = true;
                    let mut runtime = Runtime::new(app).unwrap();
                    render(&mut runtime, 800., 600.);
                    let margin = if style == SideSheetStyle::Detached {
                        16.
                    } else {
                        0.
                    };
                    assert_eq!(
                        bounds(&runtime, "sheet"),
                        Rect::new(
                            if left { margin } else { 800. - 256. - margin },
                            margin,
                            256.,
                            600. - 2. * margin,
                        )
                    );
                    let reserved = if presentation == SideSheetPresentation::StandardCoplanar {
                        256. + 2. * margin
                    } else {
                        0.
                    };
                    assert_eq!(
                        bounds(&runtime, "sheet-body"),
                        Rect::new(if left { reserved } else { 0. }, 0., 800. - reserved, 600.,)
                    );
                    let modal = presentation == SideSheetPresentation::Modal;
                    let sheet = runtime
                        .dom()
                        .get(runtime.dom().by_id("sheet").unwrap())
                        .unwrap();
                    assert_eq!(sheet.name(), TITLE);
                    assert_eq!(sheet.role(), Role::Dialog);
                    assert_eq!(sheet.dialog_heading_target(), Some("sheet-title"));
                    assert!(!sheet.is_tab_stop());
                    assert_eq!(
                        sheet.style().background,
                        if modal {
                            theme.colors.surface_container_low
                        } else {
                            theme.colors.surface
                        }
                    );
                    assert_eq!(
                        sheet.box_shadow_layers(),
                        theme.elevation(if modal {
                            Elevation::Level1
                        } else {
                            Elevation::Level0
                        })
                    );
                    assert_eq!(
                        sheet.style().corner_radii(),
                        match (style, modal, left) {
                            (SideSheetStyle::Detached, _, _) => shape::LARGE,
                            (_, true, true) => shape::LARGE_END,
                            (_, true, false) => shape::LARGE_START,
                            _ => shape::NONE,
                        }
                    );
                    let layer = runtime
                        .dom()
                        .get(runtime.dom().by_id("sheet-layer").unwrap())
                        .unwrap();
                    if modal {
                        assert_eq!(
                            bounds(&runtime, "sheet-layer"),
                            Rect::new(0., 0., 800., 600.)
                        );
                        assert_eq!(layer.style().background.3, 82);
                        assert_eq!(runtime.focused(), Some("sheet-close"));
                    } else {
                        assert_eq!(layer.style().background, Color::TRANSPARENT);
                    }
                    let dom = runtime.dom();
                    let close_id = dom.by_id("sheet-close").unwrap();
                    let face_id = dom.children(close_id).next().unwrap();
                    let icon_id = dom.children(face_id).next().unwrap();
                    let computed = runtime.computed().unwrap();
                    let close = computed.nodes[close_id.index()].bounds;
                    let face = computed.nodes[face_id.index()].bounds;
                    let icon = computed.nodes[icon_id.index()].bounds;
                    assert_eq!(dom.press_ripple_paint_target(close_id), Some(face_id));
                    for id in CALLER_ARTWORK_IDS {
                        assert_eq!(
                            dom.get(dom.by_id(id).unwrap()).unwrap().name(),
                            "Caller-owned artwork"
                        );
                    }
                    let panel = bounds(&runtime, "sheet");
                    let title = bounds(&runtime, "sheet-title");
                    let content = runtime
                        .dom()
                        .get(runtime.dom().by_id("sheet-content").unwrap())
                        .unwrap();
                    let heading = runtime
                        .dom()
                        .get(runtime.dom().by_id("sheet-title").unwrap())
                        .unwrap();
                    assert_eq!(content.style().padding, 24.);
                    assert_eq!(heading.style().foreground, theme.colors.on_surface_variant);
                    assert_eq!((close.width, close.height), (48., 48.));
                    assert_eq!((face.width, face.height), (40., 40.));
                    assert_eq!((icon.width, icon.height), (24., 24.));
                    if direction == LayoutDirection::LeftToRight {
                        assert_eq!(title.x, panel.x + 24.);
                        assert_eq!(close.x, title.x + title.width);
                        assert_eq!(icon.x + icon.width + 24., panel.x + panel.width);
                    } else {
                        assert_eq!(icon.x, panel.x + 24.);
                        assert_eq!(close.x + close.width, title.x);
                        assert_eq!(title.x + title.width + 24., panel.x + panel.width);
                    }
                }
            }
        }
    }
}

#[test]
fn standard_overlay_keeps_exposed_controls_live_and_shields_covered_controls() {
    let mut runtime = Runtime::new(Sheet::new(SideSheetPresentation::StandardOverlay)).unwrap();
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    assert_eq!(runtime.focused(), Some("opener"));
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "main-action");
    assert_eq!(runtime.app().main_clicks, 1);
    assert_eq!(runtime.focused(), Some("main-action"));
    runtime.dispatch(Event::Cancel).unwrap();
    assert!(runtime.app().open);
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "covered-action");
    assert_eq!(runtime.app().covered_clicks, 0);
    assert!(runtime.app().open);
}

#[test]
fn standard_escape_is_local_and_restores_nested_focus_without_overwriting_an_override() {
    let mut runtime = Runtime::new(Sheet::new(SideSheetPresentation::StandardCoplanar)).unwrap();
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    render(&mut runtime, 800., 600.);
    runtime.dispatch(Event::Cancel).unwrap();
    assert!(runtime.app().open);
    for _ in 0..4 {
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
    }
    assert_eq!(runtime.focused(), Some("inner-action"));
    runtime.dispatch(Event::Cancel).unwrap();
    assert!(!runtime.app().open);
    assert_eq!(runtime.focused(), Some("opener"));
    assert!(runtime.dom().by_id("sheet").is_none());
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "custom-fallback");
    assert_eq!(runtime.focused(), Some("main-action"));
    assert!(!runtime.app().open);
    render(&mut runtime, 800., 600.);
    assert_eq!(bounds(&runtime, "sheet-body").width, 800.);
}

#[test]
fn focus_falls_back_to_the_opener_only_when_the_explicit_target_is_removed() {
    let mut runtime = Runtime::new(Sheet::new(SideSheetPresentation::StandardCoplanar)).unwrap();
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "temporary");
    assert!(runtime.app().open);
    assert!(runtime.dom().by_id("temporary").is_none());
    assert_eq!(runtime.focused(), Some("nested-opener"));

    runtime.dispatch(Event::Cancel).unwrap();
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    render(&mut runtime, 800., 600.);
    for _ in 0..7 {
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
    }
    assert_eq!(runtime.focused(), Some("temporary"));
    runtime.dispatch(Event::Cancel).unwrap();
    assert!(!runtime.app().open);
    assert!(runtime.dom().by_id("nested-opener").is_none());
    assert_eq!(runtime.focused(), Some("opener"));
}

#[test]
fn the_modal_closes_on_scrim_or_escape_and_restores_the_opener() {
    let mut app = Sheet::new(SideSheetPresentation::Modal);
    app.style = SideSheetStyle::Detached;
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    render(&mut runtime, 800., 600.);
    assert_eq!(runtime.focused(), Some("sheet-close"));
    let frame = runtime.accessibility_frame().unwrap();
    assert!(frame
        .activation_target(runtime.dom().by_id("main-action").unwrap())
        .is_none());
    assert!(frame
        .activation_target(runtime.dom().by_id("sheet-close").unwrap())
        .is_some());
    click(&mut runtime, "main-action");
    assert_eq!(runtime.app().main_clicks, 0);
    assert!(!runtime.app().open);
    assert_eq!(runtime.focused(), Some("opener"));
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    render(&mut runtime, 800., 600.);
    press(&mut runtime, 799., 300.);
    assert!(
        !runtime.app().open,
        "the detached margin is outside the dialog"
    );
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    runtime.dispatch(Event::Cancel).unwrap();
    assert!(!runtime.app().open);
    assert_eq!(runtime.focused(), Some("opener"));
}

#[test]
fn escape_dismisses_a_nested_modal_before_its_standard_sheet() {
    let mut runtime = Runtime::new(Sheet::new(SideSheetPresentation::StandardOverlay)).unwrap();
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "opener");
    render(&mut runtime, 800., 600.);
    click(&mut runtime, "nested-opener");
    render(&mut runtime, 800., 600.);
    assert_eq!(runtime.focused(), Some("nested-close"));
    runtime.dispatch(Event::Cancel).unwrap();
    assert!(!runtime.app().nested);
    assert!(runtime.app().open);
    assert_eq!(runtime.focused(), Some("nested-opener"));
    runtime.dispatch(Event::Cancel).unwrap();
    assert!(!runtime.app().open);
    assert_eq!(runtime.focused(), Some("opener"));
}

#[test]
fn narrow_detached_dialog_wraps_its_large_title_and_scrolls_below_the_header() {
    let mut app = Sheet::new(SideSheetPresentation::Modal);
    app.style = SideSheetStyle::Detached;
    app.direction = LayoutDirection::RightToLeft;
    app.scale = 2.;
    app.open = true;
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime, 236., 460.);
    assert_eq!(bounds(&runtime, "sheet"), Rect::new(16., 16., 204., 428.));
    let title = bounds(&runtime, "sheet-title");
    let close = bounds(&runtime, "sheet-close");
    assert!(title.height > 44.);
    assert_eq!((close.width, close.height), (48., 48.));
    let content = bounds(&runtime, "sheet-content");
    let content_id = runtime.dom().by_id("sheet-content").unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    assert!(frame
        .scroll_page_target(content_id, AccessibilityScrollDirection::Down)
        .is_some());
    runtime
        .dispatch(Event::Scroll {
            x: content.x + 20.,
            y: content.y + 20.,
            delta_x: 0.,
            delta_y: 160.,
        })
        .unwrap();
    render(&mut runtime, 236., 460.);
    assert!(runtime.scroll_metrics("sheet-content").unwrap().offset.1 > 0.);
    assert_eq!(bounds(&runtime, "sheet-title"), title);
    assert_eq!(bounds(&runtime, "sheet-close"), close);
}

fn sheet_frame(rt: &mut Runtime<Sheet>, time: f64) {
    rt.set_time(time);
    render(rt, 640., 480.);
}

#[test]
fn dragging_an_open_sheet_measures_the_detached_margin_and_commits_once() {
    for (direction, style, sign, margin) in [
        (LayoutDirection::LeftToRight, SideSheetStyle::Docked, 1., 0.),
        (
            LayoutDirection::RightToLeft,
            SideSheetStyle::Detached,
            -1.,
            16.,
        ),
    ] {
        let mut sheet = Sheet::new(SideSheetPresentation::Modal);
        sheet.open = true;
        sheet.direction = direction;
        sheet.style = style;
        sheet.motion = Some(SideSheetMotion::new(true));
        let mut rt = Runtime::new(sheet).unwrap();
        sheet_frame(&mut rt, 0.);
        let panel = bounds(&rt, "sheet");
        let x = panel.x + panel.width * 0.5 - sign * 80.;
        let y = panel.y + 240.;
        let travel = panel.width + margin;
        rt.dispatch_touch(Event::PointerDown { x, y }).unwrap();
        rt.dispatch_touch(Event::PointerMove {
            x: x + sign * travel * 0.25,
            y,
        })
        .unwrap();
        sheet_frame(&mut rt, 16.);
        assert_eq!(rt.app().travel, Some(travel));
        assert!(rt.app().motion.as_ref().unwrap().is_dragging());
        assert!((bounds(&rt, "sheet").x - panel.x - sign * travel * 0.25).abs() < 0.01);
        rt.dispatch_touch(Event::PointerUp {
            x: x + sign * travel * 0.75,
            y,
        })
        .unwrap();
        sheet_frame(&mut rt, 48.);
        assert!(rt.app().open);
        assert!(rt.app().motion.as_ref().unwrap().is_settling());
        assert!(rt.activate("main-action").is_err());
        sheet_frame(&mut rt, 350.);
        sheet_frame(&mut rt, 400.);
        assert!(!rt.app().open);
        assert_eq!(rt.app().swipes, 1);
        assert!(rt.dom().by_id("sheet").is_none());
        assert_eq!(rt.app().main_clicks, 0);
    }
}

#[test]
fn an_exiting_sheet_uses_the_host_palette_and_gives_up_actions_before_it_disappears() {
    let canvas = surface_app::SystemColorPair {
        background: Color::rgb(3, 4, 5),
        foreground: Color::rgb(215, 227, 239),
    };
    let palette = surface_app::SystemContrastColors::new(canvas, canvas, canvas);
    for presentation in [
        SideSheetPresentation::StandardCoplanar,
        SideSheetPresentation::StandardOverlay,
        SideSheetPresentation::Modal,
    ] {
        let mut sheet = Sheet::new(presentation);
        sheet.contrast = DisplayContrast::Forced(palette);
        sheet.motion = Some(SideSheetMotion::new(false));
        let mut rt = Runtime::new(sheet).unwrap();
        sheet_frame(&mut rt, 0.);
        rt.activate("opener").unwrap();
        sheet_frame(&mut rt, 16.);
        sheet_frame(&mut rt, 310.);
        let node = |id| rt.dom().get(rt.dom().by_id(id).unwrap()).unwrap();
        assert_eq!(node("sheet-close").name(), "Close");
        assert_eq!(node("sheet").style().background, canvas.background);
        assert_eq!(node("sheet").style().border_color, canvas.foreground);
        assert_eq!(node("sheet").style().border_width, 1.);
        rt.activate("sheet-close").unwrap();
        sheet_frame(&mut rt, 320.);
        sheet_frame(&mut rt, 390.);
        assert!(!rt.app().open);
        assert!(rt.dom().by_id("sheet").is_some());
        assert!(rt.activate("inner-action").is_err());
        assert!(rt.activate("main-action").unwrap());
        assert_eq!(rt.app().main_clicks, 1);
        rt.set_reduced_motion(true);
        sheet_frame(&mut rt, 405.);
        assert_eq!(rt.app().swipes, 0);
        assert!(rt.dom().by_id("sheet").is_none());
    }
}
