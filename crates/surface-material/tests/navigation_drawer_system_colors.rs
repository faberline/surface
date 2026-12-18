use surface::{Color, ExtendedPaintOp, Node, PaintOp, Role, TextMeasurer};
use surface_app::{Application, Event, Runtime, SystemColorPair, SystemContrastColors, View};
use surface_material::{
    shape::LayoutDirection, ChoiceState, ModalNavigationDrawerOptions, NavigationDrawerItem, Theme,
    VectorIcon,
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
}
impl Application for App {
    type Message = usize;
    fn update(&mut self, message: usize) {
        self.hits += message;
    }
    fn view(&self) -> View<usize> {
        let theme = Theme::light();
        let destinations = ["selected", "ordinary", "disabled"]
            .into_iter()
            .enumerate()
            .map(|(i, id)| {
                theme.navigation_drawer_item_with_system_colors(
                    NavigationDrawerItem {
                        id,
                        label: id,
                        accessible_name: id,
                        icon: &self.icon,
                        direction: LayoutDirection::RightToLeft,
                        state: ChoiceState {
                            selected: i == 0,
                            disabled: i == 2,
                        },
                        message: 1,
                    },
                    colors(),
                )
            });
        let options = ModalNavigationDrawerOptions {
            id: "drawer",
            name: "Navigation",
            navigation_name: "Destinations",
            close_name: "Close",
            direction: LayoutDirection::RightToLeft,
        };
        View::new(Node::new(Role::Window, "test")).children([
            theme.modal_navigation_drawer_with_system_colors(options, destinations, 10, colors())
        ])
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size * 1.5)
    }
}
fn app() -> Runtime<App> {
    Runtime::new(App {
        hits: 0,
        icon: VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]).unwrap(),
    })
    .unwrap()
}
fn bounds(r: &Runtime<App>, id: &str) -> surface::Rect {
    r.computed().unwrap().nodes[r.dom().by_id(id).unwrap().index()].bounds
}
#[test]
fn host_colors_selection_focus_and_disabled_cue_are_preserved() {
    let mut r = app();
    r.render(600., 400., &mut Metrics).unwrap();
    let node = |id| r.dom().get(r.dom().by_id(id).unwrap()).unwrap();
    assert_eq!(
        node("drawer").style().background,
        colors().canvas.background
    );
    assert_eq!(
        node("selected").style().background,
        colors().highlight.background
    );
    assert_eq!(node("ordinary").style().background, Color::TRANSPARENT);
    assert!(node("disabled").is_disabled());
    let cue = bounds(&r, "disabled-disabled-cue");
    assert!(cue.width > 0. && cue.height > 0.);
    assert_eq!(
        node("drawer").box_shadow_layers(),
        [surface::BoxShadow::NONE; 2]
    );
}
#[test]
fn pointer_waves_cancel_and_reduced_motion_remains_static() {
    for touch in [false, true] {
        let mut r = app();
        r.set_time(0.);
        r.render_extended(600., 400., &mut Metrics).unwrap();
        let face = bounds(&r, "ordinary");
        let (x, y) = (face.x + face.width / 2., face.y + face.height / 2.);
        if touch {
            r.dispatch_touch(Event::PointerDown { x, y }).unwrap();
        } else {
            r.dispatch(Event::PointerDown { x, y }).unwrap();
        }
        r.set_time(1.);
        r.render_extended(600., 400., &mut Metrics).unwrap();
        // A touch ripple starts 150 ms after the first frame.
        r.set_time(if touch { 251. } else { 101. });
        let wave = r.render_extended(600., 400., &mut Metrics).unwrap();
        assert!(wave.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color().3 > 0 && path.color().3 < 255 && path.points().iter().all(|p| p[0] >= face.x - 0.01 && p[0] <= face.x + face.width + 0.01 && p[1] >= face.y - 0.01 && p[1] <= face.y + face.height + 0.01))));
        assert!(r.cancel_pointer().unwrap());
        if touch {
            r.dispatch_touch(Event::PointerUp { x, y }).unwrap();
        } else {
            r.dispatch(Event::PointerUp { x, y }).unwrap();
        }
        assert_eq!(r.app().hits, 0);
        let mut r = app();
        r.set_reduced_motion(true);
        r.set_time(199.);
        r.render_extended(600., 400., &mut Metrics).unwrap();
        if touch {
            r.dispatch_touch(Event::PointerDown { x, y }).unwrap();
        } else {
            r.dispatch(Event::PointerDown { x, y }).unwrap();
        }
        r.set_time(200.);
        let frame = r.render_extended(600., 400., &mut Metrics).unwrap();
        assert!(frame.ops().iter().any(|op| matches!(op, ExtendedPaintOp::Legacy(PaintOp::Quad { rect, color, .. } | PaintOp::Shape { rect, color, .. }) if *rect == face && color.3 > 0 && color.3 < 255)));
        if touch {
            r.dispatch_touch(Event::PointerUp { x, y }).unwrap();
        } else {
            r.dispatch(Event::PointerUp { x, y }).unwrap();
        }
        assert_eq!(r.app().hits, 1);
    }
}

#[test]
fn standard_system_sheet_and_heading_use_host_canvas_roles() {
    use surface_material::{StandardNavigationDrawerMode, StandardNavigationDrawerOptions};
    struct Standard;
    impl Application for Standard {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn view(&self) -> View<()> {
            let theme = Theme::light();
            let options = StandardNavigationDrawerOptions {
                id: "standard",
                navigation_name: "Navigation",
                headline: Some("Title"),
                direction: LayoutDirection::RightToLeft,
            };
            let content = View::new(Node::new(Role::Group, "content"));
            View::new(Node::new(Role::Window, "test")).children([theme
                .standard_navigation_drawer_layout_with_system_colors(
                    options,
                    StandardNavigationDrawerMode::Permanent,
                    [],
                    content,
                    colors(),
                )])
        }
    }
    let mut runtime = Runtime::new(Standard).unwrap();
    runtime.render(400., 240., &mut Metrics).unwrap();
    let sheet = runtime
        .dom()
        .get(runtime.dom().by_id("standard").unwrap())
        .unwrap();
    assert_eq!(sheet.style().background, colors().canvas.background);
    assert_eq!(sheet.style().border_color, colors().canvas.foreground);
    assert_eq!(sheet.style().border_width, 1.);
    let heading = runtime
        .dom()
        .children(runtime.dom().by_id("standard").unwrap())
        .next()
        .unwrap();
    let label = runtime.dom().children(heading).next().unwrap();
    assert_eq!(
        runtime.dom().get(label).unwrap().style().foreground,
        colors().canvas.foreground
    );
}
