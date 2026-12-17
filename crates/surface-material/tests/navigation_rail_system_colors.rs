use surface::{Align, Color, ExtendedPaintOp, Length, Node, PaintOp, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, SystemColorPair, SystemContrastColors, View};
use surface_material::{
    shape::LayoutDirection, ChoiceState, ModalWideNavigationRailOptions, NavigationRailItem, Theme,
    VectorIcon, WideNavigationRailMode,
};
fn colors() -> SystemContrastColors {
    let canvas = SystemColorPair {
        background: Color(0, 0, 0, 255),
        foreground: Color(255, 255, 255, 255),
    };
    let highlight = SystemColorPair {
        background: Color(20, 40, 100, 255),
        foreground: Color(250, 250, 250, 255),
    };
    SystemContrastColors::new(canvas, canvas, highlight)
}
struct App {
    hits: usize,
    icon: VectorIcon,
    mode: u8,
}
impl Application for App {
    type Message = usize;
    fn update(&mut self, n: usize) {
        self.hits += n;
    }
    fn view(&self) -> View<usize> {
        let theme = Theme::light();
        let item = |id, selected, disabled| NavigationRailItem {
            id,
            label: id,
            accessible_name: id,
            icon: &self.icon,
            state: ChoiceState { selected, disabled },
            message: 1,
        };
        let selected = item("selected", true, false);
        let ordinary = item("ordinary", false, false);
        let disabled = item("disabled", false, true);
        let root = View::new(
            Node::new(Role::Window, "test")
                .styled(Style::row().height(Length::Px(500.)).align(Align::Stretch)),
        );
        if self.mode == 0 {
            root.children([theme.navigation_rail_with_system_colors(
                "rail",
                "Navigation",
                [selected, ordinary, disabled]
                    .into_iter()
                    .map(|item| theme.navigation_rail_item_with_system_colors(item, colors())),
                colors(),
            )])
        } else {
            let mode = if self.mode == 1 {
                WideNavigationRailMode::Collapsed
            } else {
                WideNavigationRailMode::Expanded
            };
            let items = [selected, ordinary, disabled].into_iter().map(|item| {
                theme.wide_navigation_rail_item_with_system_colors(
                    mode,
                    LayoutDirection::RightToLeft,
                    item,
                    None,
                    colors(),
                )
            });
            if self.mode >= 3 {
                let options = ModalWideNavigationRailOptions {
                    id: "rail",
                    name: "Navigation",
                    navigation_name: "Destinations",
                    close_name: "Close",
                    direction: LayoutDirection::RightToLeft,
                };
                if self.mode == 3 {
                    root.children([theme.modal_wide_navigation_rail_with_system_colors(
                        options,
                        items,
                        10,
                        colors(),
                    )])
                } else {
                    root.children(
                        theme.animated_modal_wide_navigation_rail_with_system_colors(
                            options,
                            items,
                            10,
                            true,
                            surface_material::ModalWideNavigationRailCollapse::Retain,
                            surface_material::WideNavigationRailMotionFrame {
                                rail: 1.,
                                slide: 1.,
                                scrim: 1.,
                            },
                            colors(),
                        ),
                    )
                }
            } else {
                root.children([theme.scrollable_wide_navigation_rail_with_system_colors(
                    "rail",
                    "Navigation",
                    mode,
                    None,
                    items,
                    colors(),
                )])
            }
        }
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, t: &str, s: f32, _: Option<f32>) -> (f32, f32) {
        (t.len() as f32 * s * 0.5, s * 1.5)
    }
}
fn app(mode: u8) -> Runtime<App> {
    Runtime::new(App {
        hits: 0,
        icon: VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap(),
        mode,
    })
    .unwrap()
}
fn bounds(r: &Runtime<App>, id: &str) -> surface::Rect {
    r.computed().unwrap().nodes[r.dom().by_id(id).unwrap().index()].bounds
}
#[test]
fn roles_and_non_color_disabled_cue_cover_all_rail_forms() {
    for mode in 0..5 {
        let mut r = app(mode);
        r.render(600., 500., &mut Metrics).unwrap();
        let node = |id| r.dom().get(r.dom().by_id(id).unwrap()).unwrap();
        assert_eq!(node("rail").style().background, colors().canvas.background);
        assert_eq!(
            node("selected-indicator").style().background,
            colors().highlight.background
        );
        assert!(node("disabled").is_disabled());
        let cue = bounds(&r, "disabled-disabled-cue");
        assert!(cue.width > 0. && cue.height > 0.);
    }
}
#[test]
fn rail_destinations_accept_bounded_waves_and_cancel() {
    for mode in 0..5 {
        for touch in [false, true] {
            let mut r = app(mode);
            r.set_time(0.);
            r.render_extended(600., 500., &mut Metrics).unwrap();
            let hit = bounds(&r, "ordinary");
            let (x, y) = (hit.x + hit.width / 2., hit.y + hit.height / 2.);
            let target = r
                .dom()
                .press_ripple_paint_target(r.dom().by_id("ordinary").unwrap());
            assert_eq!(target, r.dom().by_id("ordinary-indicator"), "mode={mode}");
            if touch {
                r.dispatch_touch(Event::PointerDown { x, y }).unwrap();
            } else {
                r.dispatch(Event::PointerDown { x, y }).unwrap();
            }
            r.set_time(1.);
            r.render_extended(600., 500., &mut Metrics).unwrap();
            // A touch ripple starts 150 ms after the first frame.
            r.set_time(if touch { 251. } else { 101. });
            let frame = r.render_extended(600., 500., &mut Metrics).unwrap();
            let face = bounds(&r, "ordinary-indicator");
            assert!(frame.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color().3>0 && path.color().3<255 && path.points().iter().all(|p| p[0]>=face.x-0.01 && p[0]<=face.x+face.width+0.01 && p[1]>=face.y-0.01 && p[1]<=face.y+face.height+0.01))), "mode={mode} touch={touch} hit={hit:?} face={face:?}");
            assert!(r.cancel_pointer().unwrap());
            if touch {
                r.dispatch_touch(Event::PointerUp { x, y }).unwrap();
            } else {
                r.dispatch(Event::PointerUp { x, y }).unwrap();
            }
            assert_eq!(r.app().hits, 0);
            let mut r = app(mode);
            r.set_reduced_motion(true);
            r.set_time(199.);
            r.render_extended(600., 500., &mut Metrics).unwrap();
            if touch {
                r.dispatch_touch(Event::PointerDown { x, y }).unwrap();
            } else {
                r.dispatch(Event::PointerDown { x, y }).unwrap();
            }
            r.set_time(200.);
            let frame = r.render_extended(600., 500., &mut Metrics).unwrap();
            assert!(frame.ops().iter().any(|op| matches!(op, ExtendedPaintOp::Legacy(PaintOp::Quad {rect,color,..} | PaintOp::Shape {rect,color,..}) if *rect==face && color.3>0 && color.3<255)));
            if touch {
                r.dispatch_touch(Event::PointerUp { x, y }).unwrap();
            } else {
                r.dispatch(Event::PointerUp { x, y }).unwrap();
            }
            assert_eq!(r.app().hits, 1);
        }
    }
}

#[test]
fn animated_system_item_keeps_motion_geometry_and_ripple() {
    struct Animated {
        icon: VectorIcon,
        hits: usize,
    }
    impl Application for Animated {
        type Message = ();
        fn update(&mut self, _: ()) {
            self.hits += 1;
        }
        fn view(&self) -> View<()> {
            let theme = Theme::light();
            let item = |id, disabled| NavigationRailItem {
                id,
                label: id,
                accessible_name: id,
                icon: &self.icon,
                state: ChoiceState {
                    selected: false,
                    disabled,
                },
                message: (),
            };
            let children = [
                theme.animated_wide_navigation_rail_item_with_system_colors(
                    0.5,
                    LayoutDirection::RightToLeft,
                    item("enabled", false),
                    colors(),
                ),
                theme.animated_wide_navigation_rail_item_with_system_colors(
                    0.5,
                    LayoutDirection::RightToLeft,
                    item("disabled", true),
                    colors(),
                ),
            ];
            View::new(
                Node::new(Role::Window, "test")
                    .styled(Style::row().height(Length::Px(500.)).align(Align::Stretch)),
            )
            .children([theme.animated_wide_navigation_rail_with_system_colors(
                "rail",
                "Navigation",
                surface_material::WideNavigationRailMotionFrame {
                    rail: 0.5,
                    slide: 0.,
                    scrim: 0.,
                },
                None,
                children,
                colors(),
            )])
        }
    }
    let mut r = Runtime::new(Animated {
        icon: VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap(),
        hits: 0,
    })
    .unwrap();
    r.set_time(0.);
    r.render_extended(600., 500., &mut Metrics).unwrap();
    let rect = |r: &Runtime<Animated>, id| {
        r.computed().unwrap().nodes[r.dom().by_id(id).unwrap().index()].bounds
    };
    let cue = rect(&r, "disabled-disabled-cue");
    assert!(cue.width > 0. && cue.height > 0.);
    let hit = rect(&r, "enabled");
    let face = rect(&r, "enabled-motion-indicator");
    let (x, y) = (hit.x + hit.width / 2., hit.y + hit.height / 2.);
    r.dispatch(Event::PointerDown { x, y }).unwrap();
    r.set_time(1.);
    r.render_extended(600., 500., &mut Metrics).unwrap();
    r.set_time(101.);
    let paint = r.render_extended(600., 500., &mut Metrics).unwrap();
    assert!(paint.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color().3>0 && path.color().3<255 && path.points().iter().all(|p| p[0]>=face.x-0.01 && p[0]<=face.x+face.width+0.01 && p[1]>=face.y-0.01 && p[1]<=face.y+face.height+0.01))));
    assert!(r.cancel_pointer().unwrap());
    r.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(r.app().hits, 0);
}

#[test]
fn inline_touch_pans_only_the_rail() {
    struct LongRail {
        icon: VectorIcon,
        hits: usize,
    }
    impl Application for LongRail {
        type Message = ();
        fn update(&mut self, _: ()) {
            self.hits += 1;
        }
        fn view(&self) -> View<()> {
            let theme = Theme::light();
            let ids = ["a", "b", "c", "d", "e", "f", "g", "h"];
            let items = ids.into_iter().map(|id| {
                theme.wide_navigation_rail_item_with_system_colors(
                    WideNavigationRailMode::Collapsed,
                    LayoutDirection::LeftToRight,
                    NavigationRailItem {
                        id,
                        label: id,
                        accessible_name: id,
                        icon: &self.icon,
                        state: ChoiceState {
                            selected: id == "a",
                            disabled: false,
                        },
                        message: (),
                    },
                    None,
                    colors(),
                )
            });
            View::new(
                Node::new(Role::Window, "test")
                    .styled(Style::row().height(Length::Px(200.)).align(Align::Stretch)),
            )
            .children([theme.scrollable_wide_navigation_rail_with_system_colors(
                "rail",
                "Navigation",
                WideNavigationRailMode::Collapsed,
                None,
                items,
                colors(),
            )])
        }
    }
    let mut r = Runtime::new(LongRail {
        icon: VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap(),
        hits: 0,
    })
    .unwrap();
    r.render(320., 200., &mut Metrics).unwrap();
    let area = r.computed().unwrap().nodes[r.dom().by_id("rail-scroll").unwrap().index()].bounds;
    let (x, y) = (area.x + area.width / 2., area.y + area.height - 10.);
    r.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    r.dispatch_touch(Event::PointerMove { x, y: y - 80. })
        .unwrap();
    r.dispatch_touch(Event::PointerUp { x, y: y - 80. })
        .unwrap();
    r.render(320., 200., &mut Metrics).unwrap();
    assert!(r.scroll_metrics("rail-scroll").unwrap().offset.1 > 0.);
    assert_eq!(r.app().hits, 0);
    assert_eq!(
        r.dom()
            .get(r.dom().by_id("a").unwrap())
            .unwrap()
            .is_current_page(),
        Some(true)
    );
}

#[test]
fn baseline_system_rail_pans_without_activation() {
    struct Long {
        icon: VectorIcon,
        hits: usize,
    }
    impl Application for Long {
        type Message = ();
        fn update(&mut self, _: ()) {
            self.hits += 1;
        }
        fn view(&self) -> View<()> {
            let theme = Theme::light();
            let items = ["a", "b", "c", "d", "e", "f", "g", "h"]
                .into_iter()
                .map(|id| {
                    theme.navigation_rail_item_with_system_colors(
                        NavigationRailItem {
                            id,
                            label: id,
                            accessible_name: id,
                            icon: &self.icon,
                            state: ChoiceState {
                                selected: id == "a",
                                disabled: false,
                            },
                            message: (),
                        },
                        colors(),
                    )
                });
            View::new(
                Node::new(Role::Window, "test")
                    .styled(Style::row().height(Length::Px(200.)).align(Align::Stretch)),
            )
            .children([theme.navigation_rail_with_system_colors(
                "rail",
                "Navigation",
                items,
                colors(),
            )])
        }
    }
    let mut r = Runtime::new(Long {
        icon: VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap(),
        hits: 0,
    })
    .unwrap();
    r.render(320., 200., &mut Metrics).unwrap();
    let area = r.computed().unwrap().nodes[r.dom().by_id("rail").unwrap().index()].bounds;
    let (x, y) = (area.x + area.width / 2., area.y + area.height - 10.);
    r.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    r.dispatch_touch(Event::PointerMove { x, y: y - 80. })
        .unwrap();
    r.dispatch_touch(Event::PointerUp { x, y: y - 80. })
        .unwrap();
    r.render(320., 200., &mut Metrics).unwrap();
    assert!(r.scroll_metrics("rail").unwrap().offset.1 > 0.);
    assert_eq!(r.app().hits, 0);
}
