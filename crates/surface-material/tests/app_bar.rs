use surface::{Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, View};
use surface_material::{
    shape::{self, LayoutDirection},
    typography, AppBarContent, AppBarKind, AppBarOptions, Elevation, Theme,
};

const CHINESE_TITLE: &str = "協作工作區的完整顯示設定";
const CHINESE_SUBTITLE: &str = "自訂專案、成員與通知";

#[derive(Clone, Copy)]
enum Message {
    Change(f32, bool),
    Search,
    ActivateLeading,
    ActivateAction,
}

struct Demo {
    theme: Theme,
    kind: AppBarKind,
    direction: LayoutDirection,
    collapse: f32,
    scrolled: bool,
    subtitle: bool,
    scale: f32,
    title: &'static str,
    search_label: &'static str,
    search_opens: u32,
}

impl Demo {
    fn new(kind: AppBarKind) -> Self {
        Self {
            theme: Theme::light(),
            kind,
            direction: LayoutDirection::LeftToRight,
            collapse: 0.,
            scrolled: false,
            subtitle: false,
            scale: 1.,
            title: "Workspace",
            search_label: "搜尋協作工作區",
            search_opens: 0,
        }
    }
}

impl Application for Demo {
    type Message = Message;

    fn text_scale(&self) -> f32 {
        self.scale
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            Message::Change(collapse, scrolled) => {
                self.collapse = collapse;
                self.scrolled = scrolled;
            }
            Message::Search => self.search_opens += 1,
            Message::ActivateLeading | Message::ActivateAction => {}
        }
    }

    fn view(&self) -> View<Self::Message> {
        let button = |id, name, message| {
            View::new(
                Node::new(Role::Button, name).id(id).styled(
                    Style::column()
                        .width(Length::Px(48.))
                        .height(Length::Px(48.)),
                ),
            )
            .accessible_activation()
            .on_press(message)
        };
        View::new(Node::new(Role::Window, "Workspace")).children([self.theme.app_bar(
            AppBarOptions {
                id: "app-bar",
                title: self.title,
                subtitle: self.subtitle.then_some(CHINESE_SUBTITLE),
                kind: self.kind,
                direction: self.direction,
                collapse: self.collapse,
                scrolled: self.scrolled,
            },
            AppBarContent {
                leading: Some(button("back", "Previous", Message::ActivateLeading)),
                actions: vec![
                    button("edit", "Edit", Message::ActivateAction),
                    button("more", "More", Message::ActivateAction),
                ],
                search: (self.kind == AppBarKind::Search).then(|| {
                    self.theme.app_bar_search_entry_in_direction(
                        "search",
                        self.search_label,
                        self.direction,
                        Message::Search,
                    )
                }),
            },
        )])
    }
}

struct Wrapping;

impl TextMeasurer for Wrapping {
    fn measure(&mut self, text: &str, size: f32, limit: Option<f32>) -> (f32, f32) {
        let width: f32 = text
            .chars()
            .map(|character| size * if character.is_ascii() { 0.5 } else { 1. })
            .sum();
        let available = limit.unwrap_or(width).max(1.);
        (
            width.min(available),
            size * 1.5 * (width / available).ceil().max(1.),
        )
    }
}

fn layout(app: &mut Runtime<Demo>, width: f32) {
    app.render(width, 600., &mut Wrapping).unwrap();
}

fn node<'a, A: Application>(app: &'a Runtime<A>, id: &str) -> &'a Node {
    app.dom().get(app.dom().by_id(id).unwrap()).unwrap()
}

fn bounds(app: &Runtime<Demo>, id: &str) -> Rect {
    app.computed().unwrap().nodes[app.dom().by_id(id).unwrap().index()].bounds
}

fn center(rect: Rect) -> f32 {
    rect.x + rect.width / 2.
}

#[test]
fn flexible_endpoints_match_the_pinned_height_and_text_tokens() {
    for (kind, bare_height, subtitle_height, title_font, subtitle_font) in [
        (
            AppBarKind::MediumFlexible,
            112.,
            136.,
            typography::HEADLINE_MEDIUM,
            typography::LABEL_LARGE,
        ),
        (
            AppBarKind::LargeFlexible,
            120.,
            152.,
            typography::DISPLAY_SMALL,
            typography::TITLE_MEDIUM,
        ),
    ] {
        for subtitle in [false, true] {
            let mut fixture = Demo::new(kind);
            fixture.subtitle = subtitle;
            let mut app = Runtime::new(fixture).unwrap();
            layout(&mut app, 800.);
            let expanded = if subtitle {
                subtitle_height
            } else {
                bare_height
            };
            assert_eq!(kind.collapse_distance(subtitle), expanded - 64.);
            assert_eq!(bounds(&app, "app-bar").height, expanded);
            assert_eq!(bounds(&app, "app-bar-title").x, 16.);
            assert!(bounds(&app, "app-bar-title").y >= 64.);
            assert_eq!(node(&app, "app-bar-title").style().text_style(), title_font);
            if subtitle {
                assert_eq!(
                    node(&app, "app-bar-subtitle").style().text_style(),
                    subtitle_font,
                );
            }
            app.activate("more").unwrap();
            app.apply(Message::Change(1., true)).unwrap();
            layout(&mut app, 800.);
            assert_eq!(bounds(&app, "app-bar").height, 64.);
            assert!(bounds(&app, "app-bar-title").y < 64.);
            assert_eq!(
                node(&app, "app-bar-title").style().text_style(),
                typography::TITLE_LARGE,
            );
            assert_eq!(app.focused(), Some("more"));
            assert_eq!(
                app.dom()
                    .iter()
                    .filter(|(_, node)| node.role() == Role::Heading)
                    .count(),
                1
            );
        }
    }
}

#[test]
fn centered_title_under_asymmetric_actions_is_geometric_and_rtl_keeps_tab_order() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut fixture = Demo::new(AppBarKind::CenterAligned);
        fixture.direction = direction;
        let mut app = Runtime::new(fixture).unwrap();
        layout(&mut app, 320.);
        let title = bounds(&app, "app-bar-title");
        let leading = bounds(&app, "back");
        let edit = bounds(&app, "edit");
        let more = bounds(&app, "more");
        assert!((center(title) - 160.).abs() <= 0.5, "title {title:?}");
        assert_eq!(bounds(&app, "app-bar").height, 64.);
        if direction == LayoutDirection::LeftToRight {
            assert!(leading.x + leading.width <= title.x);
            assert!(title.x + title.width <= edit.x && edit.x < more.x);
        } else {
            assert!(more.x < edit.x && edit.x + edit.width <= title.x);
            assert!(title.x + title.width <= leading.x);
        }
        for id in ["back", "edit", "more"] {
            app.dispatch(Event::FocusNext { reverse: false }).unwrap();
            assert_eq!(app.focused(), Some(id));
        }
    }
}

#[test]
fn large_chinese_text_reflows_without_clipping_the_heading_or_controls() {
    for kind in [
        AppBarKind::Small,
        AppBarKind::CenterAligned,
        AppBarKind::MediumFlexible,
        AppBarKind::LargeFlexible,
    ] {
        for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
            let mut fixture = Demo::new(kind);
            fixture.title = CHINESE_TITLE;
            fixture.subtitle = true;
            fixture.direction = direction;
            fixture.scale = 2.;
            let mut app = Runtime::new(fixture).unwrap();
            for collapse in [f32::NAN, 0.4, 1.] {
                app.apply(Message::Change(collapse, false)).unwrap();
                layout(&mut app, 320.);
                let bar = bounds(&app, "app-bar");
                let title = bounds(&app, "app-bar-title");
                let subtitle = bounds(&app, "app-bar-subtitle");
                assert!(bar.height > 64.);
                for id in ["back", "edit", "more", "app-bar-title", "app-bar-subtitle"] {
                    let child = bounds(&app, id);
                    assert_eq!(child.intersect(bar), child, "{kind:?} {direction:?} {id}");
                }
                assert_eq!(node(&app, "app-bar-title").name(), CHINESE_TITLE);
                assert!(subtitle.y >= title.y + title.height);
                if matches!(kind, AppBarKind::Small | AppBarKind::CenterAligned) || collapse == 1. {
                    for id in ["back", "edit", "more"] {
                        assert_eq!(
                            title.intersect(bounds(&app, id)).width,
                            0.,
                            "{kind:?} {direction:?} {id}",
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn scroll_appearance_keeps_the_same_geometry_and_uses_theme_colors() {
    for theme in [Theme::light(), Theme::dark()] {
        let mut fixture = Demo::new(AppBarKind::Small);
        fixture.theme = theme;
        let mut app = Runtime::new(fixture).unwrap();
        layout(&mut app, 800.);
        let rest = bounds(&app, "app-bar");
        assert_eq!(
            node(&app, "app-bar").style().background,
            theme.colors.surface
        );
        assert_eq!(node(&app, "app-bar").style().corner_radii(), shape::NONE);
        assert_eq!(
            node(&app, "app-bar").box_shadow_layers(),
            theme.elevation(Elevation::Level0)
        );
        app.apply(Message::Change(1., true)).unwrap();
        layout(&mut app, 800.);
        assert_eq!(bounds(&app, "app-bar"), rest);
        assert_eq!(
            node(&app, "app-bar").style().background,
            theme.colors.surface_container
        );
        assert_eq!(
            node(&app, "app-bar").box_shadow_layers(),
            theme.elevation(Elevation::Level0)
        );
    }
}

#[test]
fn search_entry_has_a_name_and_activates_without_a_text_field() {
    let mut fixture = Demo::new(AppBarKind::Search);
    fixture.direction = LayoutDirection::RightToLeft;
    let mut app = Runtime::new(fixture).unwrap();
    layout(&mut app, 440.);
    let search = bounds(&app, "search");
    assert_eq!(search.height, 56.);
    assert_eq!(bounds(&app, "app-bar").height, 64.);
    assert_eq!(node(&app, "search").name(), "搜尋協作工作區");
    assert_eq!(node(&app, "search").role(), Role::Button);
    assert!(node(&app, "search").is_row_reversed());
    assert_eq!(node(&app, "search").style().corner_radii(), shape::FULL);
    assert_eq!(
        node(&app, "search").style().background,
        Theme::light().colors.surface_container
    );
    assert!(app.dom().by_id("app-bar-title").is_none());
    assert!(app
        .dom()
        .iter()
        .all(|(_, node)| node.role() != Role::TextInput));
    app.dispatch(Event::FocusNext { reverse: false }).unwrap();
    app.dispatch(Event::FocusNext { reverse: false }).unwrap();
    assert_eq!(app.focused(), Some("search"));
    app.dispatch(Event::Activate).unwrap();
    assert_eq!(app.app().search_opens, 1);
    layout(&mut app, 440.);
    let frame = app.accessibility_frame().unwrap();
    assert!(frame
        .activation_target(app.dom().by_id("search").unwrap())
        .is_some());

    let mut multiline = Demo::new(AppBarKind::Search);
    multiline.search_label = "搜尋協作\n工作區";
    let mut app = Runtime::new(multiline).unwrap();
    layout(&mut app, 440.);
    assert!(app.dom().by_id("search-label").is_none());
    assert!(app.dom().iter().any(|(_, node)| {
        node.text_value() == Some("搜尋協作\n工作區") && node.stable_id().is_none()
    }));
}

#[derive(Clone, Copy)]
enum VisibilityMessage {
    Set(f32),
    Press,
}
struct VisibilityDemo {
    visible: f32,
    measurement: surface_material::AppBarVisibilityMeasurement,
    presses: usize,
}
impl Application for VisibilityDemo {
    type Message = VisibilityMessage;
    fn update(&mut self, message: VisibilityMessage) {
        match message {
            VisibilityMessage::Set(fraction) => self.visible = fraction,
            VisibilityMessage::Press => self.presses += 1,
        }
    }
    fn text_scale(&self) -> f32 {
        2.
    }
    fn animation_frame(
        &mut self,
        frame: surface_app::AnimationFrame<'_>,
    ) -> surface_app::AnimationUpdate {
        self.measurement.advance("measured-bar", &frame)
    }
    fn view(&self) -> View<VisibilityMessage> {
        let theme = Theme::light();
        let action = |id, disabled| {
            View::new(
                Node::new(Role::Button, id)
                    .id(id)
                    .disabled(disabled)
                    .styled(
                        Style::column()
                            .width(Length::Px(48.))
                            .height(Length::Px(48.)),
                    ),
            )
            .on_press(VisibilityMessage::Press)
            .accessible_activation()
        };
        let bar = theme.expressive_app_bar(
            AppBarOptions {
                id: "measured-bar",
                title: CHINESE_TITLE,
                subtitle: Some(CHINESE_SUBTITLE),
                kind: AppBarKind::LargeFlexible,
                direction: LayoutDirection::LeftToRight,
                collapse: 0.,
                scrolled: false,
            },
            AppBarContent {
                leading: Some(action("visible-back", false)),
                actions: vec![
                    action("visible-action", false),
                    action("disabled-action", true),
                ],
                search: None,
            },
            surface_material::AppBarTitleAlignment::Center,
        );
        let bar = theme.app_bar_with_visibility(
            "measured-bar",
            bar,
            surface_material::AppBarVisibility {
                fraction: self.visible,
                focus_fallback: Some("fallback"),
            },
            &self.measurement,
        );
        let fallback = View::new(
            Node::new(Role::Button, "Fallback")
                .id("fallback")
                .styled(Style::column().height(Length::Px(48.))),
        )
        .on_press(VisibilityMessage::Press)
        .accessible_activation();
        View::new(Node::new(Role::Window, "Window").styled(Style::column()))
            .children([bar, fallback])
    }
}
fn draw_visibility(rt: &mut Runtime<VisibilityDemo>, width: f32) {
    for _ in 0..8 {
        rt.render(width, 900., &mut Wrapping).unwrap();
        if !rt.needs_frame() {
            return;
        }
    }
    panic!("visibility measurement did not settle")
}
#[test]
fn visibility_tracks_measured_height_and_hidden_actions_are_inert() {
    let mut rt = Runtime::new(VisibilityDemo {
        visible: 1.,
        measurement: Default::default(),
        presses: 0,
    })
    .unwrap();
    draw_visibility(&mut rt, 320.);
    let measure = rt.app().measurement.height().unwrap();
    let geometry = |rt: &Runtime<VisibilityDemo>, key: &str| {
        rt.computed().unwrap().nodes[rt.dom().by_id(key).unwrap().index()].bounds
    };
    assert!(measure > 152.);
    assert_eq!(geometry(&rt, "measured-bar").height, measure);
    assert_eq!(geometry(&rt, "measured-bar-visibility").height, measure);
    assert_eq!(geometry(&rt, "visible-action").height, 48.);
    assert!(rt.activate("disabled-action").is_err());
    assert!(rt.activate("visible-action").unwrap());
    assert_eq!(rt.focused(), Some("visible-action"));
    rt.apply(VisibilityMessage::Set(0.5)).unwrap();
    draw_visibility(&mut rt, 320.);
    assert_eq!(
        geometry(&rt, "measured-bar-visibility").height,
        measure * 0.5
    );
    assert_eq!(geometry(&rt, "measured-bar").height, measure);
    assert_eq!(geometry(&rt, "measured-bar").y, -measure * 0.5);
    let bar_node = rt.dom().by_id("measured-bar").unwrap();
    let bar_layout = &rt.computed().unwrap().nodes[bar_node.index()];
    assert!(bar_layout.clip.height <= measure * 0.5);
    assert_eq!(rt.focused(), Some("fallback"));
    assert!(rt.activate("visible-action").is_err());
    rt.apply(VisibilityMessage::Set(0.)).unwrap();
    assert_eq!(rt.focused(), Some("fallback"));
    draw_visibility(&mut rt, 320.);
    assert_eq!(geometry(&rt, "measured-bar-visibility").height, 0.);
    assert_eq!(geometry(&rt, "fallback").y, 0.);
    assert!(rt.activate("visible-action").is_err());
    assert_eq!(
        rt.computed().unwrap().hit_test(rt.dom(), 24., 24.),
        rt.dom().by_id("fallback")
    );
    let frame = rt.accessibility_frame().unwrap();
    assert!(frame
        .node(rt.dom().by_id("visible-action").unwrap())
        .is_none());
    assert_eq!(rt.app().presses, 1);
    draw_visibility(&mut rt, 240.);
    let resized = rt.app().measurement.height().unwrap();
    assert!(resized >= measure);
    rt.apply(VisibilityMessage::Set(1.)).unwrap();
    draw_visibility(&mut rt, 240.);
    assert_eq!(geometry(&rt, "measured-bar-visibility").height, resized);
    assert!(rt.activate("visible-action").unwrap());
}

struct ExpressiveDemo {
    kind: AppBarKind,
    alignment: surface_material::AppBarTitleAlignment,
    direction: LayoutDirection,
    collapse: f32,
    scale: f32,
    scrolled: bool,
    long_search: bool,
    presses: usize,
}
impl Application for ExpressiveDemo {
    type Message = Message;
    fn text_scale(&self) -> f32 {
        self.scale
    }
    fn update(&mut self, message: Message) {
        match message {
            Message::Change(collapse, scrolled) => {
                self.collapse = collapse;
                self.scrolled = scrolled;
            }
            Message::Search => self.presses += 1,
            _ => {}
        }
    }
    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let button = |id| theme.app_bar_icon_button(id, id, "×", false, Message::ActivateAction);
        let visible_label = if self.long_search {
            "搜尋很長的工作區及其完整設計紀錄"
        } else {
            "搜尋"
        };
        let search = (self.kind == AppBarKind::Search).then(|| {
            theme.app_bar_search_entry_with_options(
                surface_material::AppBarSearchEntryOptions {
                    id: "aligned-search",
                    label: "搜尋工作區",
                    visible_label,
                    direction: self.direction,
                    alignment: self.alignment,
                    scrolled: self.scrolled,
                },
                surface_app::DisplayContrast::Normal,
                Message::Search,
            )
        });
        View::new(Node::new(Role::Window, "Window").styled(Style::column())).children([theme
            .expressive_app_bar(
                AppBarOptions {
                    id: "expressive",
                    title: CHINESE_TITLE,
                    subtitle: Some(CHINESE_SUBTITLE),
                    kind: self.kind,
                    direction: self.direction,
                    collapse: self.collapse,
                    scrolled: self.scrolled,
                },
                AppBarContent {
                    leading: Some(button("expressive-back")),
                    actions: vec![button("expressive-action")],
                    search,
                },
                self.alignment,
            )])
    }
}
fn expressive(
    kind: AppBarKind,
    alignment: surface_material::AppBarTitleAlignment,
    direction: LayoutDirection,
    collapse: f32,
) -> Runtime<ExpressiveDemo> {
    Runtime::new(ExpressiveDemo {
        kind,
        alignment,
        direction,
        collapse,
        scale: 2.,
        scrolled: true,
        long_search: false,
        presses: 0,
    })
    .unwrap()
}
fn expressive_bounds(rt: &Runtime<ExpressiveDemo>, id: &str) -> Rect {
    rt.computed().unwrap().nodes[rt.dom().by_id(id).unwrap().index()].bounds
}
#[test]
fn expressive_multiline_alignment_and_scrolled_fill_cover_compact_rtl() {
    use surface::{ExtendedPaintOp, PaintOp, TextAlignment};
    use surface_material::AppBarTitleAlignment::{Center, Start};
    for kind in [
        AppBarKind::Small,
        AppBarKind::CenterAligned,
        AppBarKind::MediumFlexible,
        AppBarKind::LargeFlexible,
    ] {
        for alignment in [Start, Center] {
            for collapse in [0., 1.] {
                let mut rt = expressive(kind, alignment, LayoutDirection::RightToLeft, collapse);
                let paint = rt.render_extended(320., 1000., &mut Wrapping).unwrap();
                let title = expressive_bounds(&rt, "expressive-title");
                let subtitle = expressive_bounds(&rt, "expressive-subtitle");
                let bar = expressive_bounds(&rt, "expressive");
                assert!(bar.height >= 64. && title.height > 0. && subtitle.height > 0.);
                for id in ["expressive-back", "expressive-action"] {
                    let control = expressive_bounds(&rt, id);
                    assert_eq!((control.width, control.height), (48., 48.));
                    assert!(control.intersect(bar) == control);
                }
                let expected = if alignment == Center {
                    TextAlignment::Center
                } else {
                    TextAlignment::Right
                };
                for id in ["expressive-title", "expressive-subtitle"] {
                    let rect = expressive_bounds(&rt, id);
                    assert!(paint.ops().iter().any(|op| matches!(op, ExtendedPaintOp::AlignedText(run)
                        if run.alignment() == expected && matches!(run.run(), PaintOp::StyledText { rect: painted, .. } | PaintOp::Text { rect: painted, .. } if *painted == rect))), "{id} alignment {alignment:?}");
                }
                assert_eq!(
                    node(&rt, "expressive").style().background,
                    Theme::light().colors.surface_container
                );
                assert_eq!(
                    node(&rt, "expressive").box_shadow_layers(),
                    Theme::light().elevation(Elevation::Level0)
                );
                assert!(rt.dom().by_id("expressive-title").is_some());
            }
        }
    }
}
#[test]
fn centered_search_label_keeps_one_line_and_symmetric_icon_slots() {
    use surface_material::AppBarTitleAlignment::Center;
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut rt = expressive(AppBarKind::Search, Center, direction, 0.);
        rt.render_extended(320., 600., &mut Wrapping).unwrap();
        let entry = expressive_bounds(&rt, "aligned-search");
        let label = expressive_bounds(&rt, "aligned-search-label");
        assert!(entry.height >= 56.);
        assert_eq!(node(&rt, "aligned-search").name(), "搜尋工作區");
        assert_eq!(node(&rt, "aligned-search-label").text_value(), Some("搜尋"));
        let search_id = rt.dom().by_id("aligned-search").unwrap();
        let ax = rt.accessibility_frame().unwrap();
        assert_eq!(ax.node(search_id).unwrap().node.name(), "搜尋工作區");
        assert!(ax.activation_target(search_id).is_some());
        let clip = rt.computed().unwrap().nodes
            [rt.dom().by_id("aligned-search-label").unwrap().index()]
        .clip;
        assert_eq!(label.intersect(clip), label);
        assert_eq!(expressive_bounds(&rt, "expressive-back").width, 48.);
        assert_eq!(expressive_bounds(&rt, "expressive-action").width, 48.);
        assert_eq!(
            node(&rt, "aligned-search").box_shadow_layers(),
            Theme::light().elevation(Elevation::Level0)
        );
        assert!((center(entry) - center(label)).abs() <= 0.5);
        assert!(rt.activate("aligned-search").unwrap());
        assert_eq!(rt.app().presses, 1);
        let label_id = rt.dom().by_id("aligned-search-label").unwrap();
        assert!(!rt.dom().get(label_id).unwrap().is_focusable());
        let mut long = Runtime::new(ExpressiveDemo {
            kind: AppBarKind::Search,
            alignment: Center,
            direction,
            collapse: 0.,
            scale: 2.,
            scrolled: true,
            long_search: true,
            presses: 0,
        })
        .unwrap();
        long.render_extended(320., 600., &mut Wrapping).unwrap();
        let label = expressive_bounds(&long, "aligned-search-label");
        let node = &long.computed().unwrap().nodes
            [long.dom().by_id("aligned-search-label").unwrap().index()];
        assert!(label.width > node.clip.width);
        assert!(
            (label.height - 48.).abs() < 0.1,
            "one measured line at 200%: {}",
            label.height
        );
    }
}

#[test]
fn start_search_label_follows_logical_direction_and_keeps_full_accessible_name() {
    use surface_material::AppBarTitleAlignment::Start;
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut rt = expressive(AppBarKind::Search, Start, direction, 0.);
        rt.render_extended(320., 600., &mut Wrapping).unwrap();
        let label = expressive_bounds(&rt, "aligned-search-label");
        let node =
            &rt.computed().unwrap().nodes[rt.dom().by_id("aligned-search-label").unwrap().index()];
        assert_eq!(label.intersect(node.clip), label);
        assert_eq!(
            rt.accessibility_frame()
                .unwrap()
                .node(rt.dom().by_id("aligned-search").unwrap())
                .unwrap()
                .node
                .name(),
            "搜尋工作區"
        );
        if direction == LayoutDirection::LeftToRight {
            assert!((label.x - node.clip.x).abs() <= 0.5);
        } else {
            assert!((label.x + label.width - node.clip.x - node.clip.width).abs() <= 0.5);
        }
    }
}

#[test]
fn search_pill_is_centered_and_adapts_before_and_after_scroll() {
    use surface_material::AppBarTitleAlignment::{Center, Start};
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        for alignment in [Start, Center] {
            let mut rt = expressive(AppBarKind::Search, alignment, direction, 0.);
            rt.apply(Message::Change(0., false)).unwrap();
            for (window, available, expected) in [
                (412., 292., 292.),
                (596., 476., 312.),
                (744., 624., 312.),
                (918., 798., 399.),
            ] {
                rt.render_extended(window, 600., &mut Wrapping).unwrap();
                let search = expressive_bounds(&rt, "aligned-search");
                assert_eq!(search.width, expected, "available lane {available}");
                assert!((center(search) - window / 2.).abs() <= 0.5);
                assert_eq!(
                    node(&rt, "aligned-search").style().background,
                    Theme::light().colors.surface_container
                );
            }
            rt.apply(Message::Change(0., true)).unwrap();
            rt.render_extended(918., 600., &mut Wrapping).unwrap();
            assert_eq!(
                node(&rt, "aligned-search").style().background,
                Theme::light().colors.surface_container_highest
            );
        }
    }
}
