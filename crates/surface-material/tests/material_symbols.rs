use surface::{
    Color, ExtendedDisplayList, ExtendedPaintOp, Node, PathFill, Rect, Role, Style, TextMeasurer,
};
use surface_app::{Application, Runtime, View};
use surface_material::{IconSize, MaterialSymbol, Theme, VectorIcon};

const SIZES: [IconSize; 5] = [
    IconSize::Dp16,
    IconSize::Dp20,
    IconSize::Dp24,
    IconSize::Dp40,
    IconSize::Dp48,
];

struct App {
    dark: bool,
    icon: VectorIcon,
    size: IconSize,
    color: Option<Color>,
}

impl Application for App {
    type Message = ();

    fn update(&mut self, _: ()) {}

    fn view(&self) -> View<()> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let icon = match self.color {
            Some(color) => theme.decorative_icon_with_color("icon", &self.icon, self.size, color),
            None => theme.decorative_icon("icon", &self.icon, self.size),
        };
        View::new(Node::new(Role::Window, "Icons").styled(Style::column().padding(10.)))
            .children([icon])
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size * 1.5)
    }
}

fn paint(runtime: &mut Runtime<App>) -> ExtendedDisplayList {
    runtime.render_extended(320., 240., &mut Metrics).unwrap()
}

fn fills(paint: &ExtendedDisplayList) -> Vec<&PathFill> {
    paint
        .ops()
        .iter()
        .filter_map(|op| match op {
            ExtendedPaintOp::FillPath(path) => Some(path),
            _ => None,
        })
        .collect()
}

fn bounds(runtime: &Runtime<App>, id: &str) -> Rect {
    let node = runtime.dom().by_id(id).unwrap();
    runtime.computed().unwrap().nodes[node.index()].bounds
}

fn app(icon: &VectorIcon, size: IconSize) -> App {
    App {
        dark: false,
        icon: icon.clone(),
        size,
        color: None,
    }
}

/// Whether the even-odd fill of `path` covers the point.
fn covers(path: &PathFill, [x, y]: [f32; 2]) -> bool {
    let points = path.points();
    let mut inside = false;
    for (index, a) in points.iter().enumerate() {
        let b = points[(index + 1) % points.len()];
        if (a[1] <= y) != (b[1] <= y) && a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) > x {
            inside = !inside;
        }
    }
    inside
}

#[test]
fn svg_path_matches_the_same_polygon() {
    let polygon = VectorIcon::new([[4., 4.], [20., 4.], [20., 20.], [4., 20.]]).unwrap();
    assert_eq!(VectorIcon::from_svg_path("M4 4H20V20H4Z").unwrap(), polygon);
    assert_eq!(
        VectorIcon::from_svg_path("m4,4 16,0 0,16 -16,0 z").unwrap(),
        polygon
    );
    // A Material Symbols file is 960 units wide and its y axis starts at -960.
    assert_eq!(
        VectorIcon::from_svg_path_in_view_box(
            "M160-800h640v640H160Z",
            VectorIcon::MATERIAL_SYMBOLS_VIEW_BOX
        )
        .unwrap(),
        polygon
    );
    // A view box that is not square is centered on its short axis.
    assert_eq!(
        VectorIcon::from_svg_path_in_view_box("M2 0H10V8H2Z", [0., 0., 12., 8.]).unwrap(),
        VectorIcon::new([[4., 4.], [20., 4.], [20., 20.], [4., 20.]]).unwrap()
    );
    // A subpath without area is skipped. Material Symbols files have them.
    assert_eq!(
        VectorIcon::from_svg_path("M4 4H20V20H4Zm8 8Z").unwrap(),
        polygon
    );
}

#[test]
fn svg_path_rejects_what_it_cannot_draw() {
    for (data, view_box) in [
        ("", [0., 0., 24., 24.]),
        ("M4 4H20", [0., 0., 24., 24.]),
        ("M4 4H20V20 nonsense", [0., 0., 24., 24.]),
        // Outside the view box.
        ("M4 4H30V20H4Z", [0., 0., 24., 24.]),
        ("M-2 4H20V20H4Z", [0., 0., 24., 24.]),
        ("M4 4H20V20H4Z", [0., 0., 0., 24.]),
        ("M4 4H20V20H4Z", [0., 0., -24., 24.]),
        ("M4 4H20V20H4Z", [0., 0., f32::NAN, 24.]),
        ("M4 4H20V20H4Z", [f32::INFINITY, 0., 24., 24.]),
    ] {
        assert!(
            VectorIcon::from_svg_path_in_view_box(data, view_box).is_none(),
            "{data:?} in {view_box:?}"
        );
    }
    // More straight corners than one icon can hold.
    let mut teeth = String::from("M0 12");
    for tooth in 0..150 {
        let x = f64::from(tooth) * 0.16;
        teeth += &format!("L{x} 2L{} 12", x + 0.08);
    }
    assert!(VectorIcon::from_svg_path(&(teeth + "L24 20L0 20Z")).is_none());
}

#[test]
fn curves_become_coarser_to_fit_a_complex_path() {
    // 24 small circles need more than 256 points at the finest tolerance.
    let mut dots = String::new();
    for index in 0..24 {
        let x = 2. + f64::from(index % 8) * 2.6;
        let y = 2. + f64::from(index / 8) * 4.;
        dots += &format!("M{x} {y}a1 1 0 1 0 2 0a1 1 0 1 0-2 0Z");
    }
    let icon = VectorIcon::from_svg_path(&dots).expect("coarser curves fit");
    let mut runtime = Runtime::new(app(&icon, IconSize::Dp48)).unwrap();
    let list = paint(&mut runtime);
    let [path] = fills(&list)[..] else {
        panic!("one fill");
    };
    assert!(path.points().len() <= 256);
    let origin = bounds(&runtime, "icon");
    // The center of the first dot is filled and the gap beside it is not.
    assert!(covers(path, [origin.x + 6., origin.y + 4.]));
    assert!(!covers(path, [origin.x + 9., origin.y + 4.]));
}

#[test]
fn decorative_icon_paints_one_passive_fill_at_each_size() {
    let search = MaterialSymbol::Search.icon();
    for dark in [false, true] {
        for size in SIZES {
            let mut runtime = Runtime::new(App {
                dark,
                ..app(search, size)
            })
            .unwrap();
            let list = paint(&mut runtime);
            let area = bounds(&runtime, "icon");
            assert_eq!(
                (area.x, area.y, area.width, area.height),
                (10., 10., size.dp(), size.dp())
            );
            let [path] = fills(&list)[..] else {
                panic!("one fill");
            };
            let theme = if dark { Theme::dark() } else { Theme::light() };
            assert_eq!(path.color(), theme.colors.on_surface_variant);
            let drawn = path.rect();
            assert!(drawn.x >= area.x && drawn.y >= area.y);
            assert!(drawn.x + drawn.width <= area.x + area.width);
            assert!(drawn.y + drawn.height <= area.y + area.height);
            // The lens is a ring: its rim is filled and its middle is not.
            let unit = size.dp() / 24.;
            let at = |x: f32, y: f32| [area.x + x * unit, area.y + y * unit];
            assert!(covers(path, at(9.5, 4.)), "rim at {size:?}");
            assert!(!covers(path, at(9.5, 9.5)), "lens at {size:?}");
            assert!(covers(path, at(19., 19.)), "handle at {size:?}");
            assert!(!covers(path, at(21., 5.)), "corner at {size:?}");

            let node = runtime.dom().by_id("icon").unwrap();
            let node = runtime.dom().get(node).unwrap();
            assert_eq!(node.role(), Role::Group);
            assert_eq!(node.name(), "");
            assert!(runtime.focused().is_none());
        }
    }
}

#[test]
fn decorative_icon_uses_the_given_color() {
    let ink = Color::rgb(12, 34, 56);
    let mut runtime = Runtime::new(App {
        color: Some(ink),
        ..app(MaterialSymbol::Favorite.filled(), IconSize::Dp24)
    })
    .unwrap();
    let list = paint(&mut runtime);
    let [path] = fills(&list)[..] else {
        panic!("one fill");
    };
    assert_eq!(path.color(), ink);
    // The filled heart covers its middle; the outline does not.
    let area = bounds(&runtime, "icon");
    assert!(covers(path, [area.x + 12., area.y + 12.]));
    let mut runtime = Runtime::new(app(MaterialSymbol::Favorite.icon(), IconSize::Dp24)).unwrap();
    let list = paint(&mut runtime);
    assert!(!covers(fills(&list)[0], [area.x + 12., area.y + 12.]));
}

#[test]
fn symbols_are_listed_by_name() {
    assert!(MaterialSymbol::ALL.len() > 100);
    assert_eq!(
        MaterialSymbol::from_name("settings"),
        Some(MaterialSymbol::Settings)
    );
    assert_eq!(MaterialSymbol::Settings.name(), "settings");
    assert_eq!(MaterialSymbol::from_name("no_such_symbol"), None);
    // `close` has no separate filled drawing.
    assert_eq!(MaterialSymbol::Close.icon(), MaterialSymbol::Close.filled());
}

#[test]
fn hourglass_and_call_split_are_built_in() {
    assert_eq!(
        MaterialSymbol::from_name("hourglass_empty"),
        Some(MaterialSymbol::HourglassEmpty)
    );
    assert_eq!(MaterialSymbol::HourglassEmpty.name(), "hourglass_empty");
    assert_eq!(
        MaterialSymbol::from_name("call_split"),
        Some(MaterialSymbol::CallSplit)
    );
    assert_eq!(MaterialSymbol::CallSplit.name(), "call_split");
    // Upstream has no separate fill for these two, so the fill is the outline.
    for symbol in [MaterialSymbol::HourglassEmpty, MaterialSymbol::CallSplit] {
        assert_eq!(symbol.filled(), symbol.icon(), "{}", symbol.name());
    }
}

#[test]
fn every_symbol_draws_at_16_dp() {
    for symbol in MaterialSymbol::ALL {
        for icon in [symbol.icon(), symbol.filled()] {
            let mut runtime = Runtime::new(app(icon, IconSize::Dp16)).unwrap();
            let list = paint(&mut runtime);
            let area = bounds(&runtime, "icon");
            assert_eq!((area.width, area.height), (16., 16.), "{}", symbol.name());
            let [path] = fills(&list)[..] else {
                panic!("{}: one fill", symbol.name());
            };
            assert!(path.points().len() >= 3, "{}", symbol.name());
            let drawn = path.rect();
            assert!(drawn.width > 0. && drawn.height > 0., "{}", symbol.name());
            assert!(drawn.x >= area.x && drawn.y >= area.y, "{}", symbol.name());
            assert!(
                drawn.x + drawn.width <= area.x + area.width
                    && drawn.y + drawn.height <= area.y + area.height,
                "{}",
                symbol.name()
            );
        }
    }
}
