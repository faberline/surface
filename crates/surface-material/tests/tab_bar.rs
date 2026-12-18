use surface::{
    Color, ExtendedDisplayList, ExtendedPaintOp, Length, Node, PaintOp, Rect, Role, Style,
    TextMeasurer,
};
use surface_app::{
    AccessibilityScrollDirection, AccessibilityScrollResult, AnimationFrame, AnimationUpdate,
    Application, DisplayContrast, EditKey, Event, FrameInput, FramePress, HorizontalDrag,
    InputAnimationUpdate, Queue, Runtime, SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, BadgeContent, BadgedTabItem, SwipeableTabPanelOptions, TabActivation,
    TabBarInput, TabBarKind, TabBarLayout, TabBarMotion, TabBarOptions, TabItem, TabLabelFitError,
    TabPageSwipe, TabPageSwipeInput, TabPanelEntry, Theme, VectorIcon,
};
use surface_wgpu::TextSystem;

const KEYS: [&str; 4] = ["inbox", "disabled", "archive", "labels"];
const PANELS: [&str; 4] = [
    "panel-inbox",
    "panel-disabled",
    "panel-archive",
    "panel-labels",
];
const LABELS: [&str; 4] = ["A", "Disabled", "Archive labels", "所有已保存的分類"];

#[derive(Clone)]
enum Message {
    Select(&'static str),
    Drag(TabBarInput),
    Swipe(TabPageSwipeInput),
    Ignore,
}

struct App {
    kind: TabBarKind,
    layout: TabBarLayout,
    activation: TabActivation,
    direction: LayoutDirection,
    motion: TabBarMotion,
    swipe: Option<TabPageSwipe>,
    dark: bool,
    width: f32,
    scale: f32,
    icon: bool,
    short_labels: bool,
    panel_entry: TabPanelEntry,
    selected: &'static str,
    requests: usize,
    queue: Option<Queue<Message>>,
}

impl App {
    fn options(&self) -> TabBarOptions<'static> {
        TabBarOptions {
            id: "tabs",
            name: "Messages",
            kind: self.kind,
            layout: self.layout,
            direction: self.direction,
            available_width: self.width,
            text_scale: self.scale,
            selected: Some(self.selected),
            activation: self.activation,
        }
    }

    fn items(&self) -> impl Iterator<Item = TabItem<'static, Message>> {
        let icon = self.icon;
        let labels = if self.short_labels {
            ["A", "B", "C", "D"]
        } else {
            LABELS
        };
        KEYS.into_iter().enumerate().map(move |(i, id)| TabItem {
            id,
            label: labels[i],
            name: (i == 2).then_some("Archive, complete label"),
            icon: (icon && i != 0)
                .then(|| VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap()),
            disabled: i == 1,
            panel_id: PANELS[i],
            on_select: Message::Select(id),
        })
    }

    fn theme(&self) -> Theme {
        if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        }
    }
}

impl Application for App {
    type Message = Message;

    fn attach_queue(&mut self, queue: Queue<Message>) {
        self.queue = Some(queue);
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Select(id) => {
                self.selected = id;
                self.requests += 1;
            }
            Message::Drag(input) => {
                self.motion
                    .apply(self.options(), input, self.queue.as_ref().unwrap())
            }
            Message::Swipe(input) => {
                if let Some(swipe) = &mut self.swipe {
                    let choices = KEYS
                        .into_iter()
                        .enumerate()
                        .map(|(index, id)| (id, index == 1));
                    if let Some(id) = swipe.apply(input, self.selected, self.direction, choices) {
                        self.selected = id;
                        self.requests += 1;
                    }
                }
            }
            Message::Ignore => {}
        }
    }

    fn view(&self) -> View<Message> {
        let theme = self.theme();
        let content = match self.panel_entry {
            TabPanelEntry::Panel => View::new(Node::new(Role::Text, "").text("Active panel")),
            TabPanelEntry::Contents => button("panel-content", "Panel content"),
        };
        let selected = KEYS.iter().position(|id| *id == self.selected).unwrap();
        let bar = theme
            .tab_bar(self.options(), self.items(), &self.motion, Message::Drag)
            .unwrap();
        let panel = if let Some(swipe) = &self.swipe {
            theme.swipeable_tab_panel(
                SwipeableTabPanelOptions {
                    id: PANELS[selected],
                    tablist_id: "tabs",
                    tab_id: self.selected,
                    entry: self.panel_entry,
                    focus_fallback: None,
                },
                swipe,
                content,
                |_| button("swipe-preview-only", "Swipe preview"),
                Message::Swipe,
            )
        } else {
            theme.tab_panel(
                PANELS[selected],
                "tabs",
                self.selected,
                self.panel_entry,
                content,
            )
        };
        View::new(Node::new(Role::Group, "").styled(Style::column())).children([
            button("before", "Before"),
            bar,
            panel,
            button("after", "After"),
        ])
    }

    fn observes_frame_input(&self) -> bool {
        true
    }

    fn animation_frame_with_press_detail(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        pressed: Option<&str>,
        _: Option<FramePress<'_>>,
        hovered: Option<&str>,
    ) -> InputAnimationUpdate {
        let options = self.options();
        let appearance = self
            .motion
            .observe_interaction(options, &frame, input, pressed, hovered);
        let motion = self
            .motion
            .advance(options, &frame, self.queue.as_ref().unwrap());
        let swipe = self
            .swipe
            .as_mut()
            .map_or_else(AnimationUpdate::default, |swipe| {
                swipe.advance(&frame, self.selected)
            });
        InputAnimationUpdate {
            animation: AnimationUpdate {
                rebuild: appearance || motion.rebuild || swipe.rebuild,
                request_next: motion.request_next || swipe.request_next,
            },
            suppress_touch_activation: false,
        }
    }
}

fn button(id: &str, label: &str) -> View<Message> {
    View::new(
        Node::new(Role::Button, label)
            .id(id)
            .styled(Style::column().height(Length::Px(48.))),
    )
    .on_press(Message::Ignore)
}

struct Metrics;

#[test]
fn fit_labels_uses_real_font_metrics_and_reports_a_label_that_cannot_fit() {
    let mut app = new(
        TabBarKind::Secondary,
        TabBarLayout::Fixed,
        LayoutDirection::RightToLeft,
    );
    app.icon = true;
    app.scale = 2.;
    app.width = 1000.;
    let items: Vec<_> = app
        .items()
        .map(|item| BadgedTabItem {
            badge: if item.id == "labels" {
                BadgeContent::Count(1234)
            } else {
                BadgeContent::Hidden
            },
            item,
        })
        .collect();
    let mut fonts = TextSystem::default();
    let wide = app.options().fit_labels(&items, &mut fonts).unwrap();
    assert_eq!(wide.layout, TabBarLayout::Fixed);
    let compact = TabBarOptions {
        available_width: 320.,
        ..wide
    }
    .fit_labels(&items, &mut fonts)
    .unwrap();
    assert_eq!(compact.layout, TabBarLayout::Scrollable);
    assert_eq!(compact.selected, wide.selected);
    assert_eq!(compact.direction, wide.direction);
    assert!(matches!(
        TabBarOptions {
            available_width: 80.,
            ..wide
        }
        .fit_labels(&items, &mut fonts),
        Err(TabLabelFitError::LabelNeedsMoreRoom(_))
    ));
}

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let line_width = text.chars().count() as f32 * size * 0.62;
        let limit = width.unwrap_or(line_width).max(1.);
        (
            line_width.min(limit),
            (line_width / limit).ceil().max(1.) * size * 1.5,
        )
    }
}

fn new(kind: TabBarKind, layout: TabBarLayout, direction: LayoutDirection) -> App {
    App {
        kind,
        layout,
        activation: TabActivation::Manual,
        direction,
        motion: TabBarMotion::default(),
        swipe: None,
        dark: false,
        width: 384.,
        scale: 1.,
        icon: false,
        short_labels: false,
        panel_entry: TabPanelEntry::Panel,
        selected: "inbox",
        requests: 0,
        queue: None,
    }
}

fn tick(runtime: &mut Runtime<App>, time: f64) -> ExtendedDisplayList {
    runtime.set_time(time);
    runtime
        .render_extended(runtime.app().width, 520., &mut Metrics)
        .unwrap()
}

fn make(app: App) -> Runtime<App> {
    let mut runtime = Runtime::new(app).unwrap();
    tick(&mut runtime, 0.);
    tick(&mut runtime, 16.);
    runtime
}

fn node<'a, A: Application>(runtime: &'a Runtime<A>, id: &str) -> &'a Node {
    runtime.dom().get(runtime.dom().by_id(id).unwrap()).unwrap()
}

fn bounds(runtime: &Runtime<impl Application>, id: &str) -> Rect {
    runtime.computed().unwrap().nodes[runtime.dom().by_id(id).unwrap().index()].bounds
}

fn edit(runtime: &mut Runtime<App>, key: EditKey) {
    runtime
        .dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false,
        })
        .unwrap();
}

fn tap(runtime: &mut Runtime<App>, reverse: bool) {
    runtime.dispatch(Event::FocusNext { reverse }).unwrap();
}

fn alpha(color: Color, a: u8) -> Color {
    Color(color.0, color.1, color.2, a)
}

struct SystemInkFixture {
    kind: TabBarKind,
    badged: bool,
    contrast: DisplayContrast,
}

impl Application for SystemInkFixture {
    type Message = Message;

    fn update(&mut self, _: Message) {}

    fn view(&self) -> View<Message> {
        let canvas = SystemColorPair {
            background: Color::rgb(250, 249, 252),
            foreground: Color::rgb(28, 23, 38),
        };
        let button = SystemColorPair {
            background: Color::rgb(92, 35, 45),
            foreground: Color::rgb(255, 232, 216),
        };
        let theme = Theme::from_forced_colors(
            (canvas.background, canvas.foreground),
            (button.background, button.foreground),
            false,
        );
        let icon = VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap();
        let options = TabBarOptions {
            id: "system-tabs",
            name: "Messages",
            kind: self.kind,
            layout: TabBarLayout::Fixed,
            direction: LayoutDirection::LeftToRight,
            available_width: 192.,
            text_scale: 1.,
            selected: Some("system-inbox"),
            activation: TabActivation::Manual,
        };
        let items = [
            TabItem {
                id: "system-inbox",
                label: "Inbox",
                name: None,
                icon: None,
                disabled: false,
                panel_id: "system-inbox-panel",
                on_select: Message::Ignore,
            },
            TabItem {
                id: "system-disabled",
                label: "Disabled",
                name: None,
                icon: Some(icon),
                disabled: true,
                panel_id: "system-disabled-panel",
                on_select: Message::Ignore,
            },
        ];
        let motion = TabBarMotion::default();
        let bar = if self.badged {
            let items = items.into_iter().map(|item| BadgedTabItem {
                badge: if item.id == "system-disabled" {
                    BadgeContent::Dot
                } else {
                    BadgeContent::Hidden
                },
                item,
            });
            theme.tab_bar_with_badges_and_display_contrast(
                options,
                items,
                &motion,
                Message::Drag,
                self.contrast,
            )
        } else {
            theme.tab_bar_with_display_contrast(
                options,
                items,
                &motion,
                Message::Drag,
                self.contrast,
            )
        }
        .unwrap();
        let panel = theme.tab_panel(
            "system-inbox-panel",
            "system-tabs",
            "system-inbox",
            TabPanelEntry::Panel,
            theme.text("system-page-text", "Inbox contents"),
        );
        View::new(Node::new(Role::Group, "").styled(Style::column())).children([bar, panel])
    }
}

fn system_ink_runtime(
    kind: TabBarKind,
    badged: bool,
    disabled_text: Option<Color>,
) -> (Runtime<SystemInkFixture>, ExtendedDisplayList) {
    let canvas = SystemColorPair {
        background: Color::rgb(250, 249, 252),
        foreground: Color::rgb(28, 23, 38),
    };
    let button = SystemColorPair {
        background: Color::rgb(92, 35, 45),
        foreground: Color::rgb(255, 232, 216),
    };
    let highlight = SystemColorPair {
        background: Color::rgb(63, 24, 97),
        foreground: Color::rgb(237, 239, 254),
    };
    let colors = SystemContrastColors::new(canvas, button, highlight);
    let colors = disabled_text.map_or(colors, |ink| colors.with_disabled_text(ink));
    let contrast = DisplayContrast::Forced(colors);
    let mut runtime = Runtime::new(SystemInkFixture {
        kind,
        badged,
        contrast,
    })
    .unwrap();
    let mut metrics = Metrics;
    let display = runtime.render_extended(192., 180., &mut metrics).unwrap();
    (runtime, display)
}

#[test]
fn forced_disabled_tab_uses_host_ink_without_changing_plain_or_badged_geometry() {
    let disabled_ink = Color::rgb(119, 56, 71);
    for kind in [TabBarKind::Primary, TabBarKind::Secondary] {
        for badged in [false, true] {
            let (runtime, display) = system_ink_runtime(kind, badged, Some(disabled_ink));
            let (fallback, _) = system_ink_runtime(kind, badged, None);
            assert_eq!(
                node(&fallback, "system-disabled-label").style().foreground,
                alpha(Color::rgb(28, 23, 38), 97),
                "missing host ink keeps the legacy disabled alpha"
            );
            assert_eq!(
                node(&runtime, "system-disabled-label").style().foreground,
                disabled_ink,
                "the host disabled ink applies to the label"
            );
            assert!(node(&runtime, "system-disabled").is_disabled());
            assert_eq!(
                node(&runtime, "system-inbox").is_selected(),
                Some(true),
                "host paint leaves the selected state intact"
            );
            assert_eq!(
                node(&runtime, "system-page-text").style().foreground,
                Color::rgb(28, 23, 38),
                "panel text keeps the Canvas foreground"
            );
            assert_eq!(
                bounds(&runtime, "system-disabled"),
                bounds(&fallback, "system-disabled"),
                "the disabled tab geometry is unchanged"
            );
            assert_eq!(
                bounds(&runtime, "system-disabled-label"),
                bounds(&fallback, "system-disabled-label"),
                "the label geometry is unchanged"
            );
            assert_eq!(
                bounds(&runtime, "system-disabled-icon"),
                bounds(&fallback, "system-disabled-icon"),
                "the icon geometry is unchanged"
            );
            assert!(display.ops().iter().any(|op| matches!(
                op,
                ExtendedPaintOp::FillPath(path)
                    if path.color() == disabled_ink
                        && path.rect().intersect(bounds(&runtime, "system-disabled-icon")) == path.rect()
            )), "the optional disabled icon uses the host ink");
            if badged {
                assert!(runtime.dom().by_id("system-disabled-badge").is_some());
            }
        }
    }
}

#[test]
fn fixed_geometry_paint_and_focus_are_distinct_for_both_kinds() {
    for (kind, base_height, underline) in [
        (TabBarKind::Primary, 64., 3.),
        (TabBarKind::Secondary, 48., 2.),
    ] {
        let mut app = new(kind, TabBarLayout::Fixed, LayoutDirection::LeftToRight);
        app.icon = true;
        app.short_labels = true;
        app.dark = kind == TabBarKind::Secondary;
        let expected = app.theme();
        if !app.dark {
            assert_ne!(
                expected.colors.outline_variant,
                expected.colors.surface_variant
            );
        }
        let mut runtime = make(app);
        assert_eq!(node(&runtime, "tabs").role(), Role::TabList);
        assert_eq!(node(&runtime, "tabs").name(), "Messages");
        assert_eq!(bounds(&runtime, "tabs").height, base_height);
        assert_eq!(bounds(&runtime, "tabs-divider").height, 1.);
        assert_eq!(
            node(&runtime, "tabs-divider").style().background,
            expected.colors.outline_variant
        );
        assert_eq!(
            node(&runtime, "tabs").style().background,
            expected.colors.surface
        );
        assert_eq!(KEYS.map(|id| bounds(&runtime, id).width), [96.; 4]);
        assert_eq!(node(&runtime, "archive").name(), "Archive, complete label");
        assert_eq!(node(&runtime, "inbox").is_selected(), Some(true));
        assert_eq!(node(&runtime, "disabled").is_selected(), Some(false));
        assert!(node(&runtime, "disabled").is_disabled());
        let icon = bounds(&runtime, "archive-icon");
        let label = bounds(&runtime, "archive-label");
        assert_eq!((icon.width, icon.height), (24., 24.));
        if kind == TabBarKind::Primary {
            assert_eq!(label.y - (icon.y + icon.height), 4.);
        } else {
            assert_eq!(label.x - (icon.x + icon.width), 8.);
        }
        let pose = runtime.app().motion.indicator().unwrap();
        assert_eq!(pose.height, underline);
        assert_eq!(pose.y + pose.height, base_height - 1.);
        assert_eq!(
            pose.width,
            if kind == TabBarKind::Primary {
                24.
            } else {
                96.
            }
        );
        assert_eq!(
            node(&runtime, "disabled-label").style().foreground,
            alpha(expected.colors.on_surface, 97)
        );
        assert_eq!(
            node(&runtime, "inbox-label").style().foreground,
            if kind == TabBarKind::Primary {
                expected.colors.primary
            } else {
                expected.colors.on_surface
            }
        );
        tap(&mut runtime, false);
        tap(&mut runtime, false);
        assert_eq!(runtime.focused(), Some("inbox"));
        let paint = tick(&mut runtime, 32.);
        assert!(paint.ops().iter().any(|op| matches!(op,
            ExtendedPaintOp::Legacy(PaintOp::ShapeStroke { width, color, .. })
            | ExtendedPaintOp::Legacy(PaintOp::Stroke { width, color, .. })
            if *width == 3. && *color == expected.colors.secondary)));
    }
}

struct IconOnlyFixture {
    motion: TabBarMotion,
}

impl Application for IconOnlyFixture {
    type Message = Message;

    fn update(&mut self, _: Message) {}

    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let icon = VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap();
        let item = TabItem::icon_only(
            "icon-tab",
            "首頁",
            &icon,
            "icon-panel",
            Message::Select("inbox"),
        );
        let options = TabBarOptions {
            id: "icon-tabs",
            name: "Sections",
            kind: TabBarKind::Primary,
            layout: TabBarLayout::Fixed,
            direction: LayoutDirection::LeftToRight,
            available_width: 96.,
            text_scale: 1.,
            selected: Some("icon-tab"),
            activation: TabActivation::Manual,
        };
        theme
            .tab_bar(options, [item], &self.motion, Message::Drag)
            .unwrap()
    }
}

#[test]
fn named_icon_only_tab_uses_one_tab_node_and_a_48_dp_strip() {
    let mut runtime = Runtime::new(IconOnlyFixture {
        motion: TabBarMotion::default(),
    })
    .unwrap();
    runtime.render(120., 80., &mut Metrics).unwrap();

    assert_eq!(node(&runtime, "icon-tab").role(), Role::Tab);
    assert_eq!(node(&runtime, "icon-tab").name(), "首頁");
    assert_eq!(node(&runtime, "icon-tab").is_selected(), Some(true));
    assert_eq!(bounds(&runtime, "icon-tabs-strip").height, 48.);
    assert_eq!(bounds(&runtime, "icon-tab").height, 48.);
    let icon = bounds(&runtime, "icon-tab-icon");
    assert_eq!((icon.width, icon.height), (24., 24.));
    assert!(runtime.dom().by_id("icon-tab-label").is_none());
}

#[test]
fn icon_only_validation_requires_its_name_and_icon_and_keeps_duplicate_ids_blocked() {
    let theme = Theme::light();
    let motion = TabBarMotion::default();
    let options = TabBarOptions {
        id: "validation-tabs",
        name: "Sections",
        kind: TabBarKind::Primary,
        layout: TabBarLayout::Fixed,
        direction: LayoutDirection::LeftToRight,
        available_width: 144.,
        text_scale: 1.,
        selected: Some("one"),
        activation: TabActivation::Manual,
    };
    let icon = VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap();
    for name in ["", "   "] {
        let item = TabItem {
            id: "one",
            label: "",
            name: Some(name),
            icon: Some(icon.clone()),
            disabled: false,
            panel_id: "panel-one",
            on_select: Message::Select("inbox"),
        };
        assert!(theme
            .tab_bar(options, [item], &motion, Message::Drag)
            .is_none());
    }
    let missing_icon = TabItem {
        id: "one",
        label: "",
        name: Some("Home"),
        icon: None,
        disabled: false,
        panel_id: "panel-one",
        on_select: Message::Select("inbox"),
    };
    assert!(theme
        .tab_bar(options, [missing_icon], &motion, Message::Drag)
        .is_none());

    let one = TabItem::icon_only("one", "Home", &icon, "panel-one", Message::Select("inbox"));
    let duplicate = TabItem::icon_only(
        "one",
        "Search",
        &icon,
        "panel-two",
        Message::Select("archive"),
    );
    assert!(theme
        .tab_bar(options, [one, duplicate], &motion, Message::Drag)
        .is_none());
}

#[test]
fn manual_and_automatic_selection_keep_one_tab_stop_and_the_active_panel() {
    for activation in [TabActivation::Manual, TabActivation::Automatic] {
        let mut app = new(
            TabBarKind::Primary,
            TabBarLayout::Fixed,
            LayoutDirection::RightToLeft,
        );
        app.selected = "archive";
        app.activation = activation;
        app.panel_entry = if activation == TabActivation::Manual {
            TabPanelEntry::Panel
        } else {
            TabPanelEntry::Contents
        };
        let mut runtime = make(app);
        let automated = usize::from(activation == TabActivation::Automatic);
        tap(&mut runtime, false);
        tap(&mut runtime, false);
        assert_eq!(runtime.focused(), Some("archive"));
        assert_eq!(runtime.app().requests, 0);
        let active_tab = runtime.dom().by_id("archive").unwrap();
        let active_panel = runtime.dom().by_id("panel-archive").unwrap();
        let accessible = runtime.accessibility_frame().unwrap();
        assert_eq!(accessible.tab_panel_tab(active_panel), Some(active_tab));
        assert_eq!(
            accessible.lazy_tab_panel(runtime.dom().by_id("inbox").unwrap()),
            Some("panel-inbox")
        );
        edit(&mut runtime, EditKey::Right);
        assert_eq!(runtime.focused(), Some("inbox"), "RTL Right skips disabled");
        assert_eq!(runtime.app().requests, automated);
        assert_eq!(
            node(&runtime, if automated == 0 { "archive" } else { "inbox" }).is_selected(),
            Some(true)
        );
        runtime.dispatch(Event::Activate).unwrap();
        assert_eq!(
            runtime.app().requests,
            1,
            "already-selected activation does not repeat the request"
        );
        tick(&mut runtime, 32.);
        assert!(runtime.dom().by_id("panel-archive").is_none());
        assert!(runtime.dom().by_id("panel-inbox").is_some());
        tap(&mut runtime, false);
        assert_eq!(
            runtime.focused(),
            Some(if automated == 0 {
                "panel-inbox"
            } else {
                "panel-content"
            })
        );
        tap(&mut runtime, true);
        assert_eq!(runtime.focused(), Some("inbox"));
        edit(&mut runtime, EditKey::Up);
        assert_eq!(
            runtime.focused(),
            Some("inbox"),
            "horizontal tab arrows leave Up alone"
        );
        assert!(runtime.activate("disabled").is_err());
        assert_eq!(runtime.app().requests, 1);
    }
}

#[test]
fn both_kinds_keep_wrapped_fixed_labels_inside_equal_cells_at_200_percent() {
    for kind in [TabBarKind::Primary, TabBarKind::Secondary] {
        let mut app = new(kind, TabBarLayout::Fixed, LayoutDirection::RightToLeft);
        app.width = 320.;
        app.scale = 2.;
        app.icon = true;
        let runtime = make(app);
        for tab in KEYS {
            let rect = bounds(&runtime, tab);
            let label = bounds(&runtime, &format!("{tab}-label"));
            assert_eq!(rect.width, 80.);
            assert_eq!(rect.height, bounds(&runtime, "tabs").height);
            assert_eq!(rect.intersect(label), label);
        }
        assert!(bounds(&runtime, "labels-label").height > 80.);
        assert!(bounds(&runtime, "inbox").x > bounds(&runtime, "labels").x);
    }
}

#[test]
fn exact_interaction_ink_and_selected_pointer_feedback_never_repeat_selection() {
    for kind in [TabBarKind::Primary, TabBarKind::Secondary] {
        let mut runtime = make(new(kind, TabBarLayout::Fixed, LayoutDirection::LeftToRight));
        let theme = runtime.app().theme();
        let (rest, interactive) = (theme.colors.on_surface_variant, theme.colors.on_surface);
        assert_eq!(node(&runtime, "archive-label").style().foreground, rest);
        let tab = bounds(&runtime, "archive");
        let x = tab.x + tab.width / 2.;
        let y = tab.y + 14.;
        runtime.dispatch(Event::PointerMove { x, y }).unwrap();
        let hovered = tick(&mut runtime, 32.);
        assert_eq!(
            node(&runtime, "archive-label").style().foreground,
            interactive
        );
        assert!(hovered.ops().iter().any(|op| matches!(
            op, ExtendedPaintOp::Legacy(PaintOp::Quad { color, rect, .. })
            if *color == alpha(interactive, 20) && *rect == tab
        )));

        let tab = bounds(&runtime, "inbox");
        let x = tab.x + 17.;
        runtime.dispatch(Event::PointerDown { x, y }).unwrap();
        tick(&mut runtime, 48.);
        let held = tick(&mut runtime, 123.);
        let press_ink = if kind == TabBarKind::Primary {
            theme.colors.primary
        } else {
            interactive
        };
        assert!(held.ops().iter().any(|op| matches!(
            op, ExtendedPaintOp::FillPath(path) if path.color() == alpha(press_ink, 26)
        )));
        runtime.dispatch(Event::PointerUp { x, y }).unwrap();
        assert_eq!(runtime.app().requests, 0);
        assert_eq!(runtime.focused(), Some("inbox"));

        runtime.set_reduced_motion(true);
        runtime.dispatch(Event::PointerDown { x, y }).unwrap();
        let reduced = tick(&mut runtime, 140.);
        assert!(reduced.ops().iter().any(|op| matches!(
            op, ExtendedPaintOp::Legacy(PaintOp::Quad { color, rect, .. })
            if *color == alpha(press_ink, 26) && *rect == tab
        )));
        assert!(!reduced.ops().iter().any(|op| matches!(
            op, ExtendedPaintOp::FillPath(path) if path.color() == alpha(press_ink, 26)
        )));
        runtime.cancel_pointer().unwrap();
        assert_eq!(runtime.app().requests, 0);
    }
}

#[test]
fn keyboard_focus_keeps_the_active_indicator_and_full_divider_visible() {
    for (kind, height) in [(TabBarKind::Primary, 3.), (TabBarKind::Secondary, 2.)] {
        let mut runtime = make(new(kind, TabBarLayout::Fixed, LayoutDirection::LeftToRight));
        let colors = runtime.app().theme().colors;
        tap(&mut runtime, false);
        tap(&mut runtime, false);
        assert_eq!(runtime.focused(), Some("inbox"));
        for (id, bottom_inset) in [("inbox", height + 3.), ("archive", 1.)] {
            assert_eq!(runtime.focused(), Some(id));
            let paint = tick(&mut runtime, 64.);
            let cell = bounds(&runtime, id);
            let ring = bounds(&runtime, &format!("{id}-focus-ring"));
            assert_eq!(
                ring,
                Rect::new(cell.x, cell.y, cell.width, cell.height - bottom_inset)
            );
            let strokes: Vec<_> = paint
                .ops()
                .iter()
                .filter_map(|op| match op {
                    ExtendedPaintOp::Legacy(PaintOp::ShapeStroke {
                        rect,
                        width,
                        color,
                        corners,
                        ..
                    }) => Some((*rect, *width, *color, corners.top_left)),
                    ExtendedPaintOp::Legacy(PaintOp::Stroke {
                        rect,
                        width,
                        color,
                        radius,
                        ..
                    }) => Some((*rect, *width, *color, *radius)),
                    _ => None,
                })
                .collect();
            assert!(
                strokes.contains(&(ring, 3., colors.secondary, 14.)),
                "{id}: {ring:?}, {strokes:?}"
            );
            let strip = bounds(&runtime, "tabs");
            let divider = Rect::new(strip.x, strip.y + strip.height - 1., strip.width, 1.);
            let indicator = runtime.app().motion.indicator().unwrap();
            assert_eq!(indicator.y + indicator.height, strip.height - 1.);
            assert!(paint.ops().iter().any(|op| matches!(
                op,
                ExtendedPaintOp::Legacy(PaintOp::Quad { rect, color, .. })
                    if *rect == divider && *color == colors.outline_variant
            )));
            edit(&mut runtime, EditKey::Right);
        }
    }
}

#[test]
fn focus_reveal_and_physical_wheel_use_a_real_bounded_scroller_in_both_directions() {
    for (direction, kind) in [
        (LayoutDirection::LeftToRight, TabBarKind::Primary),
        (LayoutDirection::RightToLeft, TabBarKind::Secondary),
    ] {
        let mut app = new(kind, TabBarLayout::Scrollable, direction);
        app.width = 320.;
        app.scale = 2.;
        app.icon = true;
        let mut runtime = make(app);
        let rtl = direction == LayoutDirection::RightToLeft;
        let scroller = bounds(&runtime, "tabs-scroll");
        let first = bounds(&runtime, "inbox");
        let metrics = runtime.scroll_metrics("tabs-scroll").unwrap();
        let maximum = metrics.content.0 - metrics.viewport.0;
        assert!(maximum > 100., "{metrics:?}");
        assert_eq!(metrics.offset.0, if rtl { maximum } else { 0. });
        assert_eq!(
            if rtl {
                scroller.x + scroller.width - first.x - first.width
            } else {
                first.x - scroller.x
            },
            52.,
            "the logical edge inset is 52 dp"
        );
        assert!(KEYS.into_iter().all(|id| bounds(&runtime, id).width >= 90.));
        let wheel = |runtime: &mut Runtime<App>, delta_x| {
            runtime
                .dispatch(Event::Scroll {
                    x: scroller.x + 4.,
                    y: scroller.y + 4.,
                    delta_x,
                    delta_y: 0.,
                })
                .unwrap();
        };
        let indicator = runtime.app().motion.indicator();
        wheel(&mut runtime, if rtl { -5000. } else { 5000. });
        tick(&mut runtime, 32.);
        assert_eq!(
            runtime.scroll_metrics("tabs-scroll").unwrap().offset.0,
            if rtl { 0. } else { maximum }
        );
        assert_eq!(
            runtime.app().motion.indicator(),
            indicator,
            "scrolling does not move the content-local indicator"
        );
        assert_eq!(runtime.app().requests, 0);
        tap(&mut runtime, false);
        tap(&mut runtime, false);
        tick(&mut runtime, 48.);
        assert_eq!(runtime.focused(), Some("inbox"));
        assert_eq!(
            bounds(&runtime, "inbox").intersect(scroller),
            bounds(&runtime, "inbox")
        );
        edit(&mut runtime, EditKey::End);
        tick(&mut runtime, 64.);
        assert_eq!(runtime.focused(), Some("labels"));
        assert_eq!(
            bounds(&runtime, "labels").intersect(scroller),
            bounds(&runtime, "labels")
        );
        assert!(bounds(&runtime, "labels-label").intersect(scroller).width > 0.);
        assert_eq!(runtime.app().requests, 0);
    }
}

#[test]
fn captured_touch_scroll_previews_cancels_and_releases_without_activating() {
    let mut app = new(
        TabBarKind::Primary,
        TabBarLayout::Scrollable,
        LayoutDirection::LeftToRight,
    );
    app.width = 320.;
    let mut runtime = make(app);
    let tab = bounds(&runtime, "archive");
    let scroller = bounds(&runtime, "tabs-scroll");
    let origin = (
        (tab.x + 3.).min(scroller.x + scroller.width - 3.),
        tab.y + 12.,
    );
    for cancel in [true, false] {
        runtime
            .dispatch_touch(Event::PointerDown {
                x: origin.0,
                y: origin.1,
            })
            .unwrap();
        runtime
            .dispatch_touch(Event::PointerMove {
                x: origin.0 - 74.,
                y: origin.1,
            })
            .unwrap();
        tick(&mut runtime, 48.);
        assert_eq!(runtime.scroll_metrics("tabs-scroll").unwrap().offset.0, 74.);
        assert_eq!(runtime.app().requests, 0);
        if cancel {
            runtime.cancel_pointer().unwrap();
        } else {
            runtime
                .dispatch_touch(Event::PointerUp {
                    x: origin.0 - 88.,
                    y: origin.1,
                })
                .unwrap();
        }
        tick(&mut runtime, 64.);
        assert_eq!(
            runtime.scroll_metrics("tabs-scroll").unwrap().offset.0,
            if cancel { 0. } else { 88. }
        );
        assert_eq!(runtime.focused(), None);
        assert_eq!(runtime.app().requests, 0);
    }
}

#[test]
fn accessibility_pages_and_reveals_without_activating_or_moving_focus() {
    let mut app = new(
        TabBarKind::Secondary,
        TabBarLayout::Scrollable,
        LayoutDirection::LeftToRight,
    );
    app.width = 320.;
    app.scale = 2.;
    let mut runtime = make(app);
    tap(&mut runtime, false);
    tick(&mut runtime, 32.);
    let tab = runtime.dom().by_id("labels").unwrap();
    let disabled = runtime.dom().by_id("disabled").unwrap();
    let scroll_id = runtime.dom().by_id("tabs-scroll").unwrap();
    let viewport = bounds(&runtime, "tabs-scroll");
    assert_eq!(bounds(&runtime, "labels").intersect(viewport).width, 0.);
    let frame = runtime.accessibility_frame().unwrap();
    assert!(frame.scroll_target(disabled).is_none());
    assert!(frame
        .scroll_page_target(scroll_id, AccessibilityScrollDirection::Left)
        .is_none());
    assert!(frame
        .scroll_page_target(scroll_id, AccessibilityScrollDirection::Down)
        .is_none());
    let reveal = frame
        .scroll_target(tab)
        .expect("fully clipped enabled tab can request reveal");
    assert_eq!(
        runtime.accessibility_scroll_into_view(&reveal).unwrap(),
        AccessibilityScrollResult::Scheduled
    );
    tick(&mut runtime, 48.);
    assert_eq!(
        bounds(&runtime, "labels").intersect(viewport),
        bounds(&runtime, "labels")
    );
    assert_eq!(runtime.focused(), Some("before"));
    assert_eq!(runtime.app().requests, 0);

    let before_page = runtime.scroll_metrics("tabs-scroll").unwrap().offset.0;
    let frame = runtime.accessibility_frame().unwrap();
    let back = frame
        .scroll_page_target(scroll_id, AccessibilityScrollDirection::Left)
        .unwrap();
    assert_eq!(
        runtime.accessibility_scroll_page(&back).unwrap(),
        AccessibilityScrollResult::Scheduled
    );
    tick(&mut runtime, 64.);
    assert_eq!(
        runtime.scroll_metrics("tabs-scroll").unwrap().offset.0,
        (before_page - viewport.width).max(0.)
    );
    assert_eq!(runtime.focused(), Some("before"));
    assert_eq!(runtime.app().requests, 0);
}

#[test]
fn indicator_retargets_in_place_while_semantics_update_immediately() {
    let mut runtime = make(new(
        TabBarKind::Primary,
        TabBarLayout::Fixed,
        LayoutDirection::LeftToRight,
    ));
    let first = runtime.app().motion.indicator().unwrap();
    assert!(runtime.activate("labels").unwrap());
    assert_eq!(node(&runtime, "labels").is_selected(), Some(true));
    assert!(runtime.dom().by_id("panel-labels").is_some());
    tick(&mut runtime, 100.);
    let first_moving_frame = tick(&mut runtime, 150.);
    let middle = runtime.app().motion.indicator().unwrap();
    let generation = runtime.accessibility_frame().unwrap().generation();
    let later = tick(&mut runtime, 178.);
    assert!(middle.x > first.x && middle.x < bounds(&runtime, "labels").x);
    assert!(middle.width > first.width);
    assert_eq!(middle.y, first.y);
    assert_ne!(first_moving_frame.ops(), later.ops());
    assert_eq!(
        runtime.accessibility_frame().unwrap().generation(),
        generation
    );
    assert!(later.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color() == runtime.app().theme().colors.primary)));

    let before_reversal = runtime.app().motion.indicator().unwrap();
    runtime.activate("inbox").unwrap();
    tick(&mut runtime, 178.);
    assert_eq!(runtime.app().motion.indicator().unwrap(), before_reversal);
    tick(&mut runtime, 235.);
    assert!(runtime.app().motion.indicator().unwrap().x < before_reversal.x);
    runtime.set_reduced_motion(true);
    tick(&mut runtime, 240.);
    assert_eq!(runtime.app().motion.indicator(), Some(first));
    assert_eq!(runtime.app().requests, 2);
}

#[test]
fn fixed_rejects_undersized_targets_and_preserves_legacy_builders() {
    let mut app = new(
        TabBarKind::Primary,
        TabBarLayout::Fixed,
        LayoutDirection::LeftToRight,
    );
    app.width = 191.;
    let theme = Theme::light();
    assert!(theme
        .tab_bar(app.options(), app.items(), &app.motion, Message::Drag)
        .is_none());
    struct Legacy(usize);
    impl Application for Legacy {
        type Message = ();

        fn update(&mut self, (): ()) {
            self.0 += 1;
        }

        fn view(&self) -> View<()> {
            let theme = Theme::light();
            let choice = surface_material::ChoiceState {
                selected: true,
                disabled: false,
            };
            theme.tabs(
                "legacy",
                "Legacy",
                [theme.tab("legacy-tab", "One", choice, ())],
            )
        }
    }
    let mut legacy = Runtime::new(Legacy(0)).unwrap();
    legacy.render(320., 120., &mut Metrics).unwrap();
    assert_eq!(node(&legacy, "legacy").role(), Role::TabList);
    assert_eq!(node(&legacy, "legacy-tab").is_selected(), Some(true));
    assert_eq!(bounds(&legacy, "legacy-tab").height, 48.);
    assert!(legacy.activate("legacy-tab").unwrap());
    assert_eq!(legacy.app().0, 1);
}

struct BadgedFixture {
    kind: TabBarKind,
    direction: LayoutDirection,
    width: f32,
    scale: f32,
    label: &'static str,
    icon: bool,
    motion: TabBarMotion,
    badge: BadgeContent<'static>,
    name: Option<&'static str>,
    disabled: bool,
}

impl BadgedFixture {
    fn options(&self) -> TabBarOptions<'static> {
        TabBarOptions {
            id: "badged-tabs",
            name: "Messages",
            kind: self.kind,
            layout: TabBarLayout::Fixed,
            direction: self.direction,
            available_width: self.width,
            text_scale: self.scale,
            selected: Some("one"),
            activation: TabActivation::Manual,
        }
    }
}

impl Application for BadgedFixture {
    type Message = Message;

    fn text_scale(&self) -> f32 {
        self.scale
    }

    fn update(&mut self, _: Message) {}

    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let icon = VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap();
        let item = TabItem {
            id: "one",
            label: self.label,
            name: self.name,
            icon: (self.kind == TabBarKind::Primary && self.icon).then_some(icon),
            disabled: self.disabled,
            panel_id: "panel-one",
            on_select: Message::Select("inbox"),
        };
        View::new(Node::new(Role::Group, "").styled(Style::column())).children([
            theme
                .tab_bar_with_badges(
                    self.options(),
                    [BadgedTabItem {
                        item,
                        badge: self.badge,
                    }],
                    &self.motion,
                    Message::Drag,
                )
                .unwrap(),
            theme.tab_panel(
                "panel-one",
                "badged-tabs",
                "one",
                TabPanelEntry::Panel,
                View::new(Node::new(Role::Text, "").text("Page")),
            ),
        ])
    }
}

#[test]
fn primary_icon_badge_uses_the_tab_name_and_stays_decorative() {
    let app = BadgedFixture {
        kind: TabBarKind::Primary,
        direction: LayoutDirection::LeftToRight,
        width: 160.,
        scale: 1.,
        label: "Inbox",
        icon: true,
        motion: TabBarMotion::default(),
        badge: BadgeContent::Count(123),
        name: Some("Inbox, 123 unread messages"),
        disabled: false,
    };
    let mut runtime = Runtime::new(app).unwrap();
    tick_badged(&mut runtime);

    let tab = runtime.dom().by_id("one").unwrap();
    let badge = runtime.dom().by_id("one-badge").unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(
        frame.node(tab).unwrap().node.name(),
        "Inbox, 123 unread messages"
    );
    assert!(frame.node(badge).is_none());
    assert!(frame.activation_target(badge).is_none());
    assert!(frame.focus_target(badge).is_none());
    let icon_bounds = bounds(&runtime, "one-icon");
    let badge_bounds = bounds(&runtime, "one-badge");
    assert_eq!(icon_bounds.width, 24.);
    assert!(
        (badge_bounds.y + badge_bounds.height - icon_bounds.y - 6.).abs() < 1.1,
        "icon top overlap {icon_bounds:?} {badge_bounds:?}"
    );
    assert_eq!(node(&runtime, "one").is_selected(), Some(true));
    assert!(runtime.dom().by_id("panel-one").is_some());
}

#[test]
fn default_primary_badges_fit_the_64_dp_icon_and_label_row() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut baseline = None;
        for badge in [
            BadgeContent::Hidden,
            BadgeContent::Dot,
            BadgeContent::Count(3),
        ] {
            let mut runtime = Runtime::new(BadgedFixture {
                kind: TabBarKind::Primary,
                direction,
                width: 160.,
                scale: 1.,
                label: "Flights",
                icon: true,
                motion: TabBarMotion::default(),
                badge,
                name: None,
                disabled: false,
            })
            .unwrap();
            tick_badged(&mut runtime);
            let tab = bounds(&runtime, "one");
            let icon = bounds(&runtime, "one-icon");
            let label = bounds(&runtime, "one-label");
            assert_eq!(tab.height, 64.);
            assert_eq!(label.y - (icon.y + icon.height), 4.);
            assert_eq!(*baseline.get_or_insert((icon, label)), (icon, label));
            if badge != BadgeContent::Hidden {
                let badge = bounds(&runtime, "one-badge");
                assert_eq!(badge.intersect(tab), badge);
                assert_eq!(badge.y + badge.height - icon.y, 6.);
            }
        }
    }
}

#[test]
fn primary_count_reserves_headroom_without_moving_the_icon_or_label_at_two_hundred_percent() {
    let make_runtime = |badge| {
        let app = BadgedFixture {
            kind: TabBarKind::Primary,
            direction: LayoutDirection::LeftToRight,
            width: 160.,
            scale: 2.,
            label: "A",
            icon: true,
            motion: TabBarMotion::default(),
            badge,
            name: Some("A, 9999 unread messages"),
            disabled: false,
        };
        let mut runtime = Runtime::new(app).unwrap();
        tick_badged(&mut runtime);
        runtime
    };
    let hidden = make_runtime(BadgeContent::Hidden);
    let counted = make_runtime(BadgeContent::Count(9999));
    for id in ["one", "one-content", "one-icon", "one-label"] {
        assert_eq!(bounds(&hidden, id), bounds(&counted, id), "{id}");
    }
    let tab = bounds(&counted, "one");
    let badge = bounds(&counted, "one-badge");
    assert_eq!(badge.intersect(tab), badge);
    assert!(badge.height >= 24.);
    let label_overlap = badge.intersect(bounds(&counted, "one-label"));
    assert!(label_overlap.width == 0. || label_overlap.height == 0.);
    assert!(counted.dom().by_id("one-badge").is_some());
}

#[test]
fn primary_text_only_badge_centers_inline_and_preserves_label_width() {
    let make_runtime = |badge, name| {
        let app = BadgedFixture {
            kind: TabBarKind::Primary,
            direction: LayoutDirection::LeftToRight,
            width: 160.,
            scale: 1.,
            label: "Inbox",
            icon: false,
            motion: TabBarMotion::default(),
            badge,
            name,
            disabled: false,
        };
        let mut runtime = Runtime::new(app).unwrap();
        tick_badged(&mut runtime);
        runtime
    };
    let hidden = make_runtime(BadgeContent::Hidden, Some("Inbox"));
    let counted = make_runtime(BadgeContent::Count(123), Some("Inbox, 123 unread messages"));
    let tab = bounds(&counted, "one");
    let label = bounds(&counted, "one-label");
    let badge = bounds(&counted, "one-badge");
    let content = bounds(&counted, "one-content");
    assert_eq!(tab, bounds(&hidden, "one"));
    assert!((label.width - bounds(&hidden, "one-label").width).abs() <= 1.);
    assert!((badge.y + badge.height / 2. - label.y - label.height / 2.).abs() <= 1.);
    assert!((content.x + content.width / 2. - tab.x - tab.width / 2.).abs() <= 1.);
    assert!((badge.x - label.x - label.width - 4.).abs() <= 1.);
    assert_eq!(badge.intersect(tab), badge);
}

#[test]
fn primary_indicator_insets_the_laid_out_content_and_keeps_a_24_dp_minimum() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        for (label, icon, badge) in [
            ("All", false, BadgeContent::Hidden),
            ("Search", false, BadgeContent::Hidden),
            ("Flights", false, BadgeContent::Count(3)),
            ("Flights", true, BadgeContent::Count(3)),
            ("", true, BadgeContent::Dot),
        ] {
            let mut runtime = Runtime::new(BadgedFixture {
                kind: TabBarKind::Primary,
                direction,
                width: 160.,
                scale: 1.,
                label,
                icon,
                motion: TabBarMotion::default(),
                badge,
                name: Some("Destination"),
                disabled: false,
            })
            .unwrap();
            tick_badged(&mut runtime);
            let mut motion = TabBarMotion::default();
            motion.advance(
                runtime.app().options(),
                &AnimationFrame {
                    now_ms: None,
                    reduced_motion: true,
                    dom: runtime.dom(),
                    layout: runtime.computed(),
                },
                &runtime.queue(),
            );
            let mark = motion.indicator().unwrap();
            let strip = bounds(&runtime, "badged-tabs-strip");
            let content = bounds(&runtime, "one-content");
            assert_eq!(mark.width, (content.width - 4.).max(24.));
            assert_eq!(
                mark.x + strip.x + mark.width / 2.,
                content.x + content.width / 2.
            );
            if !icon && badge != BadgeContent::Hidden {
                let label = bounds(&runtime, "one-label");
                let badge = bounds(&runtime, "one-badge");
                // Layout rounds the children and their parent to pixels independently.
                let left = label.x.min(badge.x);
                let right = (label.x + label.width).max(badge.x + badge.width);
                assert!((mark.x + strip.x - left - 2.).abs() <= 1.);
                assert!((right - mark.x - strip.x - mark.width - 2.).abs() <= 1.);
            }
        }
    }
}

#[test]
fn secondary_badge_keeps_a_four_dp_label_gap_in_both_directions() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let app = BadgedFixture {
            kind: TabBarKind::Secondary,
            direction,
            width: 160.,
            scale: 1.,
            label: "Inbox",
            icon: false,
            motion: TabBarMotion::default(),
            badge: BadgeContent::Count(123),
            name: Some("Inbox, 123 unread messages"),
            disabled: false,
        };
        let mut runtime = Runtime::new(app).unwrap();
        tick_badged(&mut runtime);
        let label = bounds(&runtime, "one-label");
        let badge = bounds(&runtime, "one-badge");
        let gap = match direction {
            LayoutDirection::LeftToRight => badge.x - (label.x + label.width),
            LayoutDirection::RightToLeft => label.x - (badge.x + badge.width),
        };
        assert!(
            (gap - 4.).abs() <= 1.,
            "direction {direction:?}: {gap}, {label:?} {badge:?}"
        );
        let badge_node = runtime.dom().by_id("one-badge").unwrap();
        let frame = runtime.accessibility_frame().unwrap();
        assert!(frame.node(badge_node).is_none());
        assert_eq!(
            frame
                .node(runtime.dom().by_id("one").unwrap())
                .unwrap()
                .node
                .name(),
            "Inbox, 123 unread messages"
        );
    }
}

#[test]
fn hidden_badge_has_no_node_and_disabled_tab_stays_disabled() {
    let app = BadgedFixture {
        kind: TabBarKind::Secondary,
        direction: LayoutDirection::LeftToRight,
        width: 160.,
        scale: 1.,
        label: "Inbox",
        icon: false,
        motion: TabBarMotion::default(),
        badge: BadgeContent::Hidden,
        name: Some("Inbox"),
        disabled: true,
    };
    let mut runtime = Runtime::new(app).unwrap();
    tick_badged(&mut runtime);
    assert!(runtime.dom().by_id("one-badge").is_none());
    assert!(node(&runtime, "one").is_disabled());
    assert_eq!(node(&runtime, "one").name(), "Inbox");
    assert!(runtime.dom().by_id("panel-one").is_some());
    let id = runtime.dom().by_id("one").unwrap();
    assert!(runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(id)
        .is_none());
    assert!(matches!(
        runtime.activate("one"),
        Err(surface_app::AppError::MissingControl(id)) if id == "one"
    ));
}

#[test]
fn generated_badge_id_collisions_reject_the_bar() {
    let theme = Theme::light();
    let motion = TabBarMotion::default();
    let options = TabBarOptions {
        id: "collision-tabs",
        name: "Messages",
        kind: TabBarKind::Secondary,
        layout: TabBarLayout::Fixed,
        direction: LayoutDirection::LeftToRight,
        available_width: 192.,
        text_scale: 1.,
        selected: Some("one"),
        activation: TabActivation::Manual,
    };
    let items = [
        BadgedTabItem {
            item: TabItem {
                id: "one",
                label: "One",
                name: None,
                icon: None,
                disabled: false,
                panel_id: "panel-one",
                on_select: Message::Ignore,
            },
            badge: BadgeContent::Dot,
        },
        BadgedTabItem {
            item: TabItem {
                id: "one-badge",
                label: "Two",
                name: None,
                icon: None,
                disabled: false,
                panel_id: "panel-two",
                on_select: Message::Ignore,
            },
            badge: BadgeContent::Hidden,
        },
    ];
    assert!(theme
        .tab_bar_with_badges(options, items, &motion, Message::Drag)
        .is_none());
}

#[test]
fn secondary_dot_is_painted_without_a_separate_accessibility_node() {
    let app = BadgedFixture {
        kind: TabBarKind::Secondary,
        direction: LayoutDirection::LeftToRight,
        width: 160.,
        scale: 1.,
        label: "Inbox",
        icon: false,
        motion: TabBarMotion::default(),
        badge: BadgeContent::Dot,
        name: Some("Inbox, new messages"),
        disabled: false,
    };
    let mut runtime = Runtime::new(app).unwrap();
    tick_badged(&mut runtime);
    assert!(runtime.dom().by_id("one-badge").is_some());
    assert_eq!(bounds(&runtime, "one-badge").width, 6.);
    let frame = runtime.accessibility_frame().unwrap();
    assert!(frame
        .node(runtime.dom().by_id("one-badge").unwrap())
        .is_none());
    assert_eq!(
        frame
            .node(runtime.dom().by_id("one").unwrap())
            .unwrap()
            .node
            .name(),
        "Inbox, new messages"
    );
}

#[test]
fn secondary_count_fits_a_narrow_rtl_tab_at_two_hundred_percent() {
    let app = BadgedFixture {
        kind: TabBarKind::Secondary,
        direction: LayoutDirection::RightToLeft,
        width: 96.,
        scale: 2.,
        label: "A",
        icon: false,
        motion: TabBarMotion::default(),
        badge: BadgeContent::Count(123),
        name: Some("A, 123 unread messages"),
        disabled: false,
    };
    let mut runtime = Runtime::new(app).unwrap();
    tick_badged(&mut runtime);
    let tab = bounds(&runtime, "one");
    let label = bounds(&runtime, "one-label");
    let badge = bounds(&runtime, "one-badge");
    assert_eq!(tab.width, 96.);
    assert_eq!(label.intersect(tab), label);
    assert_eq!(badge.intersect(tab), badge);
    let overlap = label.intersect(badge);
    assert!(overlap.width == 0. || overlap.height == 0.);
    assert!(
        (label.x - badge.x - badge.width - 4.).abs() <= 1.,
        "compact label gap {label:?} {badge:?}"
    );
}

fn tick_badged(runtime: &mut Runtime<BadgedFixture>) {
    runtime.set_time(0.);
    runtime
        .render_extended(runtime.app().width, 220., &mut Metrics)
        .unwrap();
}

#[test]
fn fixed_page_swipe_keeps_the_accessible_link_during_a_passive_preview() {
    let mut app = new(
        TabBarKind::Primary,
        TabBarLayout::Fixed,
        LayoutDirection::LeftToRight,
    );
    app.swipe = Some(TabPageSwipe::default());
    let mut runtime = make(app);
    let verify = |runtime: &Runtime<App>| {
        let frame = runtime.accessibility_frame().unwrap();
        let selected = runtime.dom().by_id("inbox").unwrap();
        let panel = runtime.dom().by_id("panel-inbox").unwrap();
        let other = runtime.dom().by_id("archive").unwrap();
        assert_eq!(frame.tab_panel_tab(panel), Some(selected));
        assert_eq!(frame.lazy_tab_panel(other), Some("panel-archive"));
    };
    verify(&runtime);
    runtime
        .apply(Message::Swipe(TabPageSwipeInput {
            drag: HorizontalDrag::Move { delta_x: -120. },
            width: 384.,
        }))
        .unwrap();
    tick(&mut runtime, 16.);
    verify(&runtime);
    assert_eq!(runtime.app().requests, 0);
    let preview = runtime.dom().by_id("swipe-preview-only").unwrap();
    assert!(runtime
        .accessibility_frame()
        .unwrap()
        .node(preview)
        .is_none());
}

#[test]
fn swiping_the_real_panel_in_both_directions_preserves_the_link_until_release() {
    for (direction, sign) in [
        (LayoutDirection::LeftToRight, -1.),
        (LayoutDirection::RightToLeft, 1.),
    ] {
        let mut app = new(TabBarKind::Secondary, TabBarLayout::Fixed, direction);
        app.swipe = Some(TabPageSwipe::default());
        let mut rt = make(app);
        let panel = bounds(&rt, "panel-inbox");
        let (x, y) = (panel.x + panel.width * 0.5, panel.y + panel.height * 0.5);
        rt.dispatch_touch(Event::PointerDown { x, y }).unwrap();
        rt.dispatch_touch(Event::PointerMove {
            x: x + sign * panel.width / 3.,
            y,
        })
        .unwrap();
        tick(&mut rt, 32.);
        let swipe = rt.app().swipe.as_ref().unwrap();
        assert_eq!(swipe.preview_tab(), Some("archive"));
        assert!((swipe.offset() - sign / 3.).abs() < 0.001);
        assert_eq!(rt.app().selected, "inbox");
        assert_eq!(rt.app().requests, 0);
        rt.dispatch_touch(Event::PointerUp {
            x: x + sign * panel.width / 3.,
            y,
        })
        .unwrap();
        tick(&mut rt, 48.);
        assert_eq!(rt.app().requests, 1);
        assert_eq!(rt.app().selected, "archive");
        assert!(rt.dom().by_id("panel-inbox").is_none());
        assert!(rt.dom().by_id("swipe-preview-only").is_none());
        let active = rt.dom().by_id("panel-archive").unwrap();
        assert_eq!(
            rt.accessibility_frame().unwrap().tab_panel_tab(active),
            rt.dom().by_id("archive")
        );
    }
}

#[test]
fn page_swipe_flick_boundaries_reject_stale_geometry_and_bad_samples() {
    let tabs = [("inbox", false), ("disabled", true), ("archive", false)];
    let ltr = LayoutDirection::LeftToRight;
    let end = |width, delta_x, velocity_x| TabPageSwipeInput {
        width,
        drag: HorizontalDrag::End {
            delta_x,
            velocity_x,
        },
    };
    for (input, expected) in [
        (end(320., -27.99, -1000.), None),
        (end(320., -28., -599.99), None),
        (end(320., -28., -600.), Some("archive")),
        (end(320., -79.9, f32::NAN), None),
        (end(320., -80., 0.), Some("archive")),
        (end(800., -95.99, 0.), None),
        (end(800., -96., 0.), Some("archive")),
        (end(320., f32::NEG_INFINITY, 0.), None),
        (end(f32::NAN, -200., 0.), None),
        (end(0., -200., 0.), None),
    ] {
        let mut pages = TabPageSwipe::default();
        assert_eq!(
            pages.apply(input, "inbox", ltr, tabs),
            expected,
            "{input:?}"
        );
        assert!(pages.offset().is_finite());
    }
    let mut pages = TabPageSwipe::default();
    assert_eq!(
        pages.apply(end(320., -100., 0.), "disabled", ltr, tabs),
        None
    );
    pages.apply(
        TabPageSwipeInput {
            width: 320.,
            drag: HorizontalDrag::Move { delta_x: -120. },
        },
        "inbox",
        ltr,
        tabs,
    );
    assert_eq!(pages.preview_tab(), Some("archive"));
    assert_eq!(pages.apply(end(384., -120., 0.), "inbox", ltr, tabs), None);
}

#[test]
fn a_programmatic_tab_change_supersedes_a_preview_or_a_pending_turn() {
    let dom = surface::MicroDom::new(Node::new(Role::Window, ""));
    let frame = |now_ms| AnimationFrame {
        dom: &dom,
        layout: None,
        now_ms: Some(now_ms),
        reduced_motion: false,
    };
    let tabs = [("inbox", false), ("archive", false), ("labels", false)];
    let motion = TabPageSwipeInput {
        width: 320.,
        drag: HorizontalDrag::Move { delta_x: -100. },
    };
    let release = TabPageSwipeInput {
        width: 320.,
        drag: HorizontalDrag::End {
            delta_x: -100.,
            velocity_x: 0.,
        },
    };
    let dir = LayoutDirection::LeftToRight;
    for pending in [true, false] {
        let mut pages = TabPageSwipe::default();
        pages.advance(&frame(0.), "inbox");
        assert_eq!(pages.apply(motion, "archive", dir, tabs), None);
        assert_eq!(pages.preview_tab(), None);
        pages.apply(motion, "inbox", dir, tabs);
        assert_eq!(pages.preview_tab(), Some("archive"));
        if pending {
            assert_eq!(pages.apply(release, "inbox", dir, tabs), Some("archive"));
        }
        let update = pages.advance(&frame(16.), "labels");
        assert!(update.rebuild);
        assert!(!update.request_next);
        assert_eq!(pages.offset(), 0.);
        assert_eq!(pages.preview_tab(), None);
        assert_eq!(pages.apply(release, "inbox", dir, tabs), None);
        let stop = pages.advance(&frame(f64::NAN), "labels");
        assert_eq!(stop, AnimationUpdate::default());
    }
}

#[test]
fn invalid_tab_identities_are_rejected_before_label_measurement() {
    let app = new(
        TabBarKind::Primary,
        TabBarLayout::Fixed,
        LayoutDirection::LeftToRight,
    );
    let options = app.options();
    let invalid = |options: TabBarOptions<'_>, items: Vec<TabItem<'_, Message>>| {
        let items: Vec<_> = items
            .into_iter()
            .map(|item| BadgedTabItem {
                item,
                badge: BadgeContent::Hidden,
            })
            .collect();
        assert!(matches!(
            options.fit_labels(&items, &mut Metrics),
            Err(TabLabelFitError::InvalidItems)
        ));
        assert!(app
            .theme()
            .tab_bar(
                options,
                items.into_iter().map(|item| item.item),
                &app.motion,
                Message::Drag
            )
            .is_none());
    };
    for opts in [
        TabBarOptions {
            id: "\t",
            ..options
        },
        TabBarOptions {
            name: " ",
            ..options
        },
        TabBarOptions {
            selected: Some("missing"),
            ..options
        },
        TabBarOptions {
            available_width: f32::NAN,
            ..options
        },
        TabBarOptions {
            available_width: 47.,
            ..options
        },
    ] {
        invalid(opts, app.items().collect());
    }
    invalid(options, Vec::new());
    for (id, panel, label) in [
        ("", "panel", "A"),
        ("a", "  ", "A"),
        ("a", "a", "A"),
        ("a", "tabs-strip", "A"),
        ("a", "panel", "  "),
    ] {
        let item = TabItem {
            id,
            panel_id: panel,
            label,
            ..app.items().next().unwrap()
        };
        invalid(
            TabBarOptions {
                selected: None,
                ..options
            },
            vec![item],
        );
    }
}

#[test]
fn fitting_badged_tabs_preserves_explicit_scrolling_and_rejects_no_space_for_text() {
    let app = new(
        TabBarKind::Primary,
        TabBarLayout::Scrollable,
        LayoutDirection::LeftToRight,
    );
    let icon = VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap();
    let items = [
        BadgedTabItem {
            item: TabItem::icon_only(
                "inbox",
                "Inbox",
                &icon,
                "panel-inbox",
                Message::Select("inbox"),
            ),
            badge: BadgeContent::Dot,
        },
        BadgedTabItem {
            item: app.items().nth(2).unwrap(),
            badge: BadgeContent::Count(10),
        },
    ];
    for text_scale in [1., 0., f32::NAN, f32::MAX] {
        let opts = TabBarOptions {
            text_scale,
            ..app.options()
        };
        assert_eq!(
            opts.fit_labels(&items, &mut Metrics).unwrap().layout,
            TabBarLayout::Scrollable
        );
    }
    let with_icon = BadgedTabItem {
        item: TabItem {
            icon: Some(icon),
            ..app.items().next().unwrap()
        },
        badge: BadgeContent::Count(42),
    };
    let narrow = TabBarOptions {
        available_width: 48.,
        kind: TabBarKind::Secondary,
        ..app.options()
    };
    assert!(matches!(
        narrow.fit_labels(&[with_icon], &mut Metrics),
        Err(TabLabelFitError::LabelNeedsMoreRoom("inbox"))
    ));
}

#[test]
fn stale_strip_events_do_not_move_a_relaid_out_or_unmounted_bar() {
    let mut app = new(
        TabBarKind::Primary,
        TabBarLayout::Scrollable,
        LayoutDirection::LeftToRight,
    );
    app.width = 240.;
    let options = app.options();
    let mut rt = make(app);
    let queue = rt.queue();
    let mut motion = TabBarMotion::default();
    let render = |motion: &mut TabBarMotion, rt: &Runtime<App>, options, layout| {
        motion.advance(
            options,
            &AnimationFrame {
                dom: rt.dom(),
                layout: if layout { rt.computed() } else { None },
                now_ms: Some(0.),
                reduced_motion: true,
            },
            &queue,
        )
    };
    let unselected = TabBarOptions {
        selected: None,
        ..options
    };
    assert!(render(&mut motion, &rt, unselected, false).request_next);
    let drag = TabBarInput::Drag(HorizontalDrag::Move { delta_x: -40. });
    motion.apply(options, drag, &queue);
    assert!(!render(&mut motion, &rt, unselected, true).request_next);
    assert_eq!(motion.indicator(), None);
    render(&mut motion, &rt, options, true);
    assert!(motion.indicator().is_some());
    let cancel = TabBarInput::Drag(HorizontalDrag::Cancel);
    for stale in [
        TabBarOptions {
            layout: TabBarLayout::Fixed,
            ..options
        },
        TabBarOptions {
            id: "second",
            ..options
        },
        TabBarOptions {
            kind: TabBarKind::Secondary,
            ..options
        },
        TabBarOptions {
            direction: LayoutDirection::RightToLeft,
            ..options
        },
        TabBarOptions {
            available_width: 250.,
            ..options
        },
        TabBarOptions {
            text_scale: 2.,
            ..options
        },
    ] {
        motion.apply(stale, drag, &queue);
        motion.apply(options, cancel, &queue);
        tick(&mut rt, 48.);
        assert_eq!(rt.scroll_metrics("tabs-scroll").unwrap().offset.0, 0.);
    }
    for event in [
        HorizontalDrag::Move { delta_x: f32::NAN },
        HorizontalDrag::End {
            delta_x: f32::INFINITY,
            velocity_x: 0.,
        },
        HorizontalDrag::End {
            delta_x: -100.,
            velocity_x: 0.,
        },
        HorizontalDrag::Cancel,
    ] {
        motion.apply(options, TabBarInput::Drag(event), &queue);
    }
    tick(&mut rt, 64.);
    assert_eq!(rt.scroll_metrics("tabs-scroll").unwrap().offset.0, 0.);
    motion.apply(options, drag, &queue);
    tick(&mut rt, 80.);
    assert_eq!(rt.scroll_metrics("tabs-scroll").unwrap().offset.0, 40.);
    render(
        &mut motion,
        &rt,
        TabBarOptions {
            id: "removed",
            ..options
        },
        true,
    );
    assert_eq!(motion.indicator(), None);
    motion.apply(options, cancel, &queue);
    tick(&mut rt, 96.);
    assert_eq!(rt.scroll_metrics("tabs-scroll").unwrap().offset.0, 40.);
}

#[test]
fn the_strip_tracks_direction_changes_except_while_tab_focus_owns_reveal() {
    let mut app = new(
        TabBarKind::Primary,
        TabBarLayout::Scrollable,
        LayoutDirection::LeftToRight,
    );
    app.width = 240.;
    let base = app.options();
    let rtl = TabBarOptions {
        direction: LayoutDirection::RightToLeft,
        ..base
    };
    let mut rt = make(app);
    let queue = rt.queue();
    let mut motion = TabBarMotion::default();
    let frame = |rt: &Runtime<App>, motion: &mut TabBarMotion, opts, focused| {
        let f = AnimationFrame {
            now_ms: None,
            reduced_motion: true,
            dom: rt.dom(),
            layout: rt.computed(),
        };
        let input = FrameInput {
            focused,
            pointer: None,
            touch: None,
            touch_cancelled: false,
        };
        let changed = motion.observe_interaction(opts, &f, input, Some("disabled"), Some("before"));
        motion.advance(opts, &f, &queue);
        changed
    };
    assert!(!frame(&rt, &mut motion, base, None));
    frame(&rt, &mut motion, rtl, None);
    tick(&mut rt, 32.);
    let view = rt.scroll_metrics("tabs-scroll").unwrap();
    assert!(view.offset.0 > 0.);
    assert_eq!(view.offset.0, view.content.0 - view.viewport.0);
    assert!(frame(&rt, &mut motion, base, Some("archive")));
    tick(&mut rt, 48.);
    assert_eq!(
        rt.scroll_metrics("tabs-scroll").unwrap().offset.0,
        view.offset.0
    );
    assert!(frame(
        &rt,
        &mut motion,
        TabBarOptions {
            available_width: 250.,
            ..base
        },
        None
    ));
    tick(&mut rt, 64.);
    assert_eq!(
        rt.scroll_metrics("tabs-scroll").unwrap().offset.0,
        view.offset.0
    );
    frame(&rt, &mut motion, rtl, None);
    frame(&rt, &mut motion, base, None);
    tick(&mut rt, 80.);
    assert_eq!(rt.scroll_metrics("tabs-scroll").unwrap().offset.0, 0.);
    assert_eq!(rt.app().requests, 0);
}
