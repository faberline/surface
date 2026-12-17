use surface::{Color, Role, TextMeasurer};
use surface_app::{Application, EditKey, Event, Runtime, View};
use surface_material::{
    shape::LayoutDirection, ChoiceState, NavigationRailItem, Theme, VectorIcon,
};

type Build = Box<dyn Fn(&Theme) -> View<()>>;
struct App(bool, Build);
impl Application for App {
    type Message = ();
    fn update(&mut self, _: ()) {}
    fn view(&self) -> View<()> {
        let theme = if self.0 {
            Theme::dark()
        } else {
            Theme::light()
        };
        self.1(&theme)
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size * 1.5)
    }
}

struct Counter {
    count: usize,
}
impl Application for Counter {
    type Message = ();
    fn update(&mut self, _: ()) {
        self.count += 1;
    }
    fn view(&self) -> View<()> {
        let theme = Theme::light();
        theme.page([theme.navigation_bar("nav", "Destinations", items(&theme, 0))])
    }
}

/// Three destinations: `a` Home, `b` Search, `c` More (disabled).
fn items(t: &Theme, sel: usize) -> Vec<View<()>> {
    [("a", "Home", "H"), ("b", "Search", "S"), ("c", "More", "M")]
        .into_iter()
        .enumerate()
        .map(|(i, (id, name, icon))| {
            t.navigation_bar_item(
                id,
                name,
                icon,
                ChoiceState {
                    selected: sel == i,
                    disabled: i == 2,
                },
                (),
            )
        })
        .collect()
}

fn render(dark: bool, sel: usize) -> (Theme, Runtime<App>) {
    let build: Build =
        Box::new(move |t| t.page([t.navigation_bar("nav", "Destinations", items(t, sel))]));
    let mut r = Runtime::new(App(dark, build)).unwrap();
    r.render(400., 300., &mut Metrics).unwrap();
    let theme = if dark { Theme::dark() } else { Theme::light() };
    (theme, r)
}

fn bounds<A: Application>(r: &Runtime<A>, id: &str) -> surface::Rect {
    let computed = r.computed().unwrap();
    computed.nodes[r.dom().by_id(id).unwrap().index()].bounds
}

fn first_child(r: &Runtime<App>, id: &str) -> surface::NodeId {
    let node = r.dom().by_id(id).unwrap();
    r.dom().children(node).next().expect("visual child")
}

#[test]
fn bar_and_items_are_80_high() {
    let (_, r) = render(false, 0);
    assert_eq!(bounds(&r, "nav").height, 80.);
    for id in ["a", "b", "c"] {
        assert_eq!(bounds(&r, id).height, 80., "item {id}");
    }
}

#[test]
fn roles_and_state() {
    let (_, r) = render(false, 0);
    let nav = r.dom().get(r.dom().by_id("nav").unwrap()).unwrap();
    assert_eq!(nav.role(), Role::Navigation);
    for (id, name) in [("a", "Home"), ("b", "Search"), ("c", "More")] {
        let node = r.dom().get(r.dom().by_id(id).unwrap()).unwrap();
        assert_eq!(node.role(), Role::Button, "{id}");
        assert_eq!(node.name(), name, "{id}");
    }
    let a = r.dom().get(r.dom().by_id("a").unwrap()).unwrap();
    let b = r.dom().get(r.dom().by_id("b").unwrap()).unwrap();
    let c = r.dom().get(r.dom().by_id("c").unwrap()).unwrap();
    assert_eq!(a.is_selected(), Some(true));
    assert_ne!(b.is_selected(), Some(true));
    assert!(c.is_disabled());
    assert!(!a.is_disabled());
}

#[test]
fn indicator_is_64_by_32_and_only_when_selected() {
    let (theme, r) = render(false, 0);
    let indicator_a = first_child(&r, "a");
    let rect = r.computed().unwrap().nodes[indicator_a.index()].bounds;
    assert_eq!((rect.width, rect.height), (64., 32.));
    assert_eq!(
        r.dom().get(indicator_a).unwrap().style().background,
        theme.colors.secondary_container
    );
    let indicator_b = first_child(&r, "b");
    assert_eq!(
        r.dom().get(indicator_b).unwrap().style().background,
        Color::TRANSPARENT
    );
}

#[test]
fn colors_use_tokens_in_both_themes() {
    for dark in [false, true] {
        let (theme, r) = render(dark, 0);
        let bar = r.dom().get(r.dom().by_id("nav").unwrap()).unwrap();
        assert_eq!(
            bar.style().background,
            theme.colors.surface_container,
            "bar dark={dark}"
        );
        let icon_of = |id: &str| {
            let indicator = first_child(&r, id);
            let icon = r.dom().children(indicator).next().expect("icon");
            r.dom().get(icon).unwrap().style().foreground
        };
        assert_eq!(
            icon_of("a"),
            theme.colors.on_secondary_container,
            "selected dark={dark}"
        );
        assert_eq!(
            icon_of("b"),
            theme.colors.on_surface_variant,
            "unselected dark={dark}"
        );
        assert_eq!(icon_of("c"), theme.outline, "disabled dark={dark}");
    }
}

#[test]
fn press_sends_the_message() {
    let mut r = Runtime::new(Counter { count: 0 }).unwrap();
    r.render(400., 300., &mut Metrics).unwrap();

    // Read the bounds before any event: dispatch clears the computed layout.
    let b = bounds(&r, "b");
    let c = bounds(&r, "c");

    let (x, y) = (b.x + b.width / 2., b.y + b.height / 2.);
    r.dispatch(Event::PointerDown { x, y }).unwrap();
    r.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(r.app().count, 1);

    let (x, y) = (c.x + c.width / 2., c.y + c.height / 2.);
    r.dispatch(Event::PointerDown { x, y }).unwrap();
    r.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(r.app().count, 1, "disabled item must not send");

    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    assert_eq!(r.focused(), Some("a"));
    r.dispatch(Event::Activate).unwrap();
    assert_eq!(r.app().count, 2);
}

#[test]
fn selection_changes_the_output() {
    let (theme, r) = render(false, 0);
    assert_eq!(
        r.dom()
            .get(first_child(&r, "a"))
            .unwrap()
            .style()
            .background,
        theme.colors.secondary_container
    );
    assert_eq!(
        r.dom()
            .get(first_child(&r, "b"))
            .unwrap()
            .style()
            .background,
        Color::TRANSPARENT
    );

    let (theme, r) = render(false, 1);
    assert_eq!(
        r.dom()
            .get(first_child(&r, "b"))
            .unwrap()
            .style()
            .background,
        theme.colors.secondary_container
    );
    assert_eq!(
        r.dom()
            .get(first_child(&r, "a"))
            .unwrap()
            .style()
            .background,
        Color::TRANSPARENT
    );
}

#[test]
fn arrow_keys_move_focus() {
    let (_, mut r) = render(false, 0);
    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    assert_eq!(r.focused(), Some("a"));

    r.dispatch(Event::Edit {
        key: EditKey::Right,
        extend: false,
        by_word: false,
    })
    .unwrap();
    assert_eq!(r.focused(), Some("b"));

    // Right again wraps past the disabled item `c` back to `a`.
    r.dispatch(Event::Edit {
        key: EditKey::Right,
        extend: false,
        by_word: false,
    })
    .unwrap();
    assert_eq!(r.focused(), Some("a"));

    r.dispatch(Event::Edit {
        key: EditKey::Left,
        extend: false,
        by_word: false,
    })
    .unwrap();
    assert_eq!(r.focused(), Some("b"));
}

#[test]
fn compact_vector_destinations_follow_physical_arrows_in_rtl() {
    let build: Build = Box::new(|theme| {
        let icon = VectorIcon::new([[2., 3.], [22., 3.], [12., 21.]]).unwrap();
        let items = [
            ("home", "首頁"),
            ("archive", "封存"),
            ("search", "搜尋"),
            ("settings", "設定"),
        ]
        .into_iter()
        .map(|(id, label)| {
            theme.navigation_bar_item_with_icon(NavigationRailItem {
                id,
                label,
                accessible_name: "",
                icon: &icon,
                state: ChoiceState {
                    selected: id == "home",
                    disabled: id == "archive",
                },
                message: (),
            })
        });
        theme.page([theme.navigation_bar_with_direction(
            "compact",
            "主要導覽",
            LayoutDirection::RightToLeft,
            items,
        )])
    });
    let mut runtime = Runtime::new(App(true, build)).unwrap();
    runtime.render(320., 240., &mut Metrics).unwrap();
    let home = runtime
        .dom()
        .get(runtime.dom().by_id("home").unwrap())
        .unwrap();
    assert_eq!(home.name(), "首頁");
    assert_eq!(home.is_current_page(), Some(true));
    for (right, left) in [
        ("home", "archive"),
        ("archive", "search"),
        ("search", "settings"),
    ] {
        assert!(bounds(&runtime, right).x > bounds(&runtime, left).x);
        assert!(bounds(&runtime, right).width >= 48.);
    }
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some("home"));
    for (key, id) in [
        (EditKey::Left, "search"),
        (EditKey::Left, "settings"),
        (EditKey::Right, "search"),
    ] {
        runtime
            .dispatch(Event::Edit {
                key,
                extend: false,
                by_word: false,
            })
            .unwrap();
        assert_eq!(runtime.focused(), Some(id));
    }
}

#[test]
fn contrast_destination_keeps_semantics_and_targets_its_indicator() {
    use surface_app::{SystemColorPair, SystemContrastColors};
    use surface_material::NavigationBarDestination;
    let canvas = SystemColorPair {
        background: Color(1, 2, 3, 255),
        foreground: Color(240, 241, 242, 255),
    };
    let highlight = SystemColorPair {
        background: Color(10, 40, 90, 255),
        foreground: Color(255, 255, 255, 255),
    };
    let colors = SystemContrastColors::new(canvas, canvas, highlight);
    let build: Build = Box::new(move |theme| {
        let icon = VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap();
        let item = NavigationRailItem {
            id: "contrast-item",
            label: "Home",
            accessible_name: "Home",
            icon: &icon,
            state: ChoiceState {
                selected: true,
                disabled: false,
            },
            message: (),
        };
        let destination = theme.navigation_bar_destination_with_contrast(
            NavigationBarDestination {
                item,
                selected_icon: None,
                badge: None,
            },
            LayoutDirection::LeftToRight,
            Some(colors),
        );
        theme.navigation_bar_with_contrast(
            "contrast-bar",
            "Navigation",
            LayoutDirection::LeftToRight,
            [destination],
            Some(colors),
        )
    });
    let mut runtime = Runtime::new(App(false, build)).unwrap();
    runtime.render(320., 160., &mut Metrics).unwrap();
    let node = runtime
        .dom()
        .get(runtime.dom().by_id("contrast-item").unwrap())
        .unwrap();
    assert_eq!(
        node.press_ripple_target_name(),
        Some("contrast-item-indicator")
    );
    let bar = runtime
        .dom()
        .get(runtime.dom().by_id("contrast-bar").unwrap())
        .unwrap();
    assert_eq!(bar.style().background, canvas.background);
    let indicator = runtime
        .dom()
        .get(runtime.dom().by_id("contrast-item-indicator").unwrap())
        .unwrap();
    assert_eq!(indicator.style().background, highlight.background);
    assert!(bounds(&runtime, "contrast-item").width >= 48.);
}

#[test]
fn retained_indicator_lane_expands_without_moving_baseline_hit_area() {
    use surface::{MicroDom, Node};
    use surface_app::AnimationFrame;
    use surface_material::{NavigationBarDestination, NavigationBarMotion};
    let dom = MicroDom::new(Node::new(Role::Window, "test"));
    for (time, reduced, expect_full) in [(Some(40.), false, false), (Some(40.), true, true)] {
        let mut motion = NavigationBarMotion::new(Some("old"));
        let frame = |now_ms, reduced_motion| AnimationFrame {
            now_ms,
            reduced_motion,
            dom: &dom,
            layout: None,
        };
        assert!(motion.advance(&frame(Some(0.), false), Some("new")).rebuild);
        motion.advance(&frame(time, reduced), Some("new"));
        let progress = motion.progress_for("new", true);
        if expect_full {
            assert_eq!(progress, 1.);
        } else {
            assert!(progress > 0. && progress < 1.);
        }
        let build: Build = Box::new(move |theme| {
            let icon = VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap();
            let item = NavigationRailItem {
                id: "new",
                label: "New",
                accessible_name: "New",
                icon: &icon,
                state: ChoiceState {
                    selected: true,
                    disabled: false,
                },
                message: (),
            };
            theme.navigation_bar_with_contrast(
                "bar",
                "Navigation",
                LayoutDirection::LeftToRight,
                [theme.navigation_bar_destination_with_motion(
                    NavigationBarDestination {
                        item,
                        selected_icon: None,
                        badge: None,
                    },
                    LayoutDirection::LeftToRight,
                    None,
                    &motion,
                )],
                None,
            )
        });
        let mut runtime = Runtime::new(App(false, build)).unwrap();
        runtime.render(320., 160., &mut Metrics).unwrap();
        let face = bounds(&runtime, "new-indicator");
        let lane = bounds(&runtime, "new-indicator-fill");
        assert!(
            (lane.width - face.width * progress).abs() < 1.1,
            "lane {lane:?}, face {face:?}, progress {progress}"
        );
        assert!((lane.x + lane.width / 2. - face.x - face.width / 2.).abs() < 1.1);
        assert!(bounds(&runtime, "new").width >= 48.);
    }
}

#[test]
fn baseline_runtime_wave_cancel_and_reduced_motion() {
    use surface::{ExtendedPaintOp, Node};
    use surface_material::NavigationBarDestination;
    struct Baseline {
        hits: usize,
        icon: VectorIcon,
    }
    impl Application for Baseline {
        type Message = ();
        fn update(&mut self, _: ()) {
            self.hits += 1;
        }
        fn view(&self) -> View<()> {
            let theme = Theme::light();
            let item = NavigationRailItem {
                id: "item",
                label: "Home",
                accessible_name: "Home",
                icon: &self.icon,
                state: ChoiceState::default(),
                message: (),
            };
            let child = theme.navigation_bar_destination_with_contrast(
                NavigationBarDestination {
                    item,
                    selected_icon: None,
                    badge: None,
                },
                LayoutDirection::LeftToRight,
                None,
            );
            View::new(Node::new(Role::Window, "test")).children([theme
                .navigation_bar_with_contrast(
                    "bar",
                    "Navigation",
                    LayoutDirection::LeftToRight,
                    [child],
                    None,
                )])
        }
    }
    let make = || {
        Runtime::new(Baseline {
            hits: 0,
            icon: VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap(),
        })
        .unwrap()
    };
    for touch in [false, true] {
        let mut r = make();
        r.set_time(0.);
        r.render_extended(320., 160., &mut Metrics).unwrap();
        let hit = bounds(&r, "item");
        let (x, y) = (hit.x + hit.width / 2., hit.y + hit.height / 2.);
        if touch {
            r.dispatch_touch(Event::PointerDown { x, y }).unwrap();
        } else {
            r.dispatch(Event::PointerDown { x, y }).unwrap();
        }
        r.set_time(1.);
        r.render_extended(320., 160., &mut Metrics).unwrap();
        // A touch ripple starts 150 ms after the first frame.
        r.set_time(if touch { 251. } else { 101. });
        let frame = r.render_extended(320., 160., &mut Metrics).unwrap();
        let face = bounds(&r, "item-indicator");
        assert!(frame.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color().3 > 0 && path.color().3 < 255 && path.points().iter().all(|p| p[0] >= face.x - 0.01 && p[0] <= face.x + face.width + 0.01 && p[1] >= face.y - 0.01 && p[1] <= face.y + face.height + 0.01))));
        assert!(r.cancel_pointer().unwrap());
        if touch {
            r.dispatch_touch(Event::PointerUp { x, y }).unwrap();
        } else {
            r.dispatch(Event::PointerUp { x, y }).unwrap();
        }
        assert_eq!(r.app().hits, 0);
        let mut r = make();
        r.set_reduced_motion(true);
        r.set_time(199.);
        r.render_extended(320., 160., &mut Metrics).unwrap();
        if touch {
            r.dispatch_touch(Event::PointerDown { x, y }).unwrap();
        } else {
            r.dispatch(Event::PointerDown { x, y }).unwrap();
        }
        r.set_time(200.);
        let frame = r.render_extended(320., 160., &mut Metrics).unwrap();
        assert!(!frame.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color().3 > 0 && path.color().3 < 255 && path.points().iter().all(|p| p[0] >= face.x - 0.01 && p[0] <= face.x + face.width + 0.01 && p[1] >= face.y - 0.01 && p[1] <= face.y + face.height + 0.01))));
        if touch {
            r.dispatch_touch(Event::PointerUp { x, y }).unwrap();
        } else {
            r.dispatch(Event::PointerUp { x, y }).unwrap();
        }
        assert_eq!(r.app().hits, 1);
    }
}

#[test]
fn forced_disabled_destination_has_a_non_color_cue() {
    use surface_app::{SystemColorPair, SystemContrastColors};
    use surface_material::NavigationBarDestination;
    let canvas = SystemColorPair {
        background: Color(0, 0, 0, 255),
        foreground: Color(255, 255, 255, 255),
    };
    let colors = SystemContrastColors::new(canvas, canvas, canvas);
    let build: Build = Box::new(move |theme| {
        let icon = VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap();
        let item = NavigationRailItem {
            id: "disabled",
            label: "Unavailable",
            accessible_name: "Unavailable",
            icon: &icon,
            state: ChoiceState {
                selected: false,
                disabled: true,
            },
            message: (),
        };
        theme.navigation_bar_with_contrast(
            "bar",
            "Navigation",
            LayoutDirection::LeftToRight,
            [theme.navigation_bar_destination_with_contrast(
                NavigationBarDestination {
                    item,
                    selected_icon: None,
                    badge: None,
                },
                LayoutDirection::LeftToRight,
                Some(colors),
            )],
            Some(colors),
        )
    });
    let mut runtime = Runtime::new(App(false, build)).unwrap();
    runtime.render(320., 160., &mut Metrics).unwrap();
    let cue = bounds(&runtime, "disabled-disabled-cue");
    assert!(cue.width > 0. && cue.height > 0.);
    assert!(runtime
        .dom()
        .get(runtime.dom().by_id("disabled").unwrap())
        .unwrap()
        .is_disabled());
}
