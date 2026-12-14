use surface::{Align, DisplayList, Length, Node, NodeId, PaintOp, Rect, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, View};
use surface_material::{
    ButtonAppearance, ButtonOptions, ButtonShape, ButtonSize, ButtonTargetDensity, IconButtonKind,
    IconButtonOptions, IconButtonShape, IconButtonSize, IconButtonWidth, MaterialIcon, Theme,
    VectorIcon,
};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Message {
    Press(&'static str),
}

struct DenseApp {
    density: ButtonTargetDensity,
    button_size: ButtonSize,
    icon_size: IconButtonSize,
    dark: bool,
    presses: Vec<&'static str>,
}

impl DenseApp {
    fn new(
        density: ButtonTargetDensity,
        button_size: ButtonSize,
        icon_size: IconButtonSize,
    ) -> Self {
        Self {
            density,
            button_size,
            icon_size,
            dark: false,
            presses: Vec::new(),
        }
    }
}

impl Application for DenseApp {
    type Message = Message;

    fn update(&mut self, message: Message) {
        let Message::Press(id) = message;
        self.presses.push(id);
    }

    fn view(&self) -> View<Message> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let icon = VectorIcon::new([[4., 4.], [20., 4.], [12., 20.]]).unwrap();

        let mut btn_a_opts = ButtonOptions::new("btn-a", "Run", 160.);
        btn_a_opts.size = self.button_size;
        btn_a_opts.appearance = ButtonAppearance::Filled;

        let mut btn_b_opts = ButtonOptions::new("btn-b", "Stop", 160.);
        btn_b_opts.size = self.button_size;
        btn_b_opts.appearance = ButtonAppearance::Tonal;

        let icon_a_opts = IconButtonOptions {
            id: "icon-a",
            name: "Refresh",
            description: None,
            kind: IconButtonKind::Standard,
            size: self.icon_size,
            width: IconButtonWidth::Default,
            shape: IconButtonShape::Round,
            disabled: false,
        };
        let icon_b_opts = IconButtonOptions {
            id: "icon-b",
            name: "Settings",
            description: None,
            kind: IconButtonKind::Tonal,
            size: self.icon_size,
            width: IconButtonWidth::Narrow,
            shape: IconButtonShape::Square,
            disabled: false,
        };

        let btn_a = theme
            .button_with_target_density(btn_a_opts, self.density, Message::Press("btn-a"))
            .unwrap();
        let btn_b = theme
            .button_with_target_density(btn_b_opts, self.density, Message::Press("btn-b"))
            .unwrap();
        let icon_a = theme
            .icon_button_with_target_density(
                icon_a_opts,
                MaterialIcon::Command(&icon),
                self.density,
                Message::Press("icon-a"),
            )
            .unwrap();
        let icon_b = theme
            .icon_button_with_target_density(
                icon_b_opts,
                MaterialIcon::Command(&icon),
                self.density,
                Message::Press("icon-b"),
            )
            .unwrap();

        let toolbar = View::new(
            Node::new(Role::Group, "Dense toolbar")
                .id("toolbar")
                .styled(Style::row().align(Align::Center).padding(8.).gap(4.)),
        )
        .children([btn_a, btn_b, icon_a, icon_b]);

        View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Percent(1.))))
            .children([toolbar])
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, value: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let natural = value.chars().count() as f32 * size * 0.6;
        let line_width = width.map_or(natural, |w| w.min(natural));
        let count = if natural <= line_width + 1e-3 {
            1.
        } else {
            (natural / line_width.max(1.)).ceil().max(1.)
        };
        (line_width, size * 1.4 * count)
    }

    fn measure_text(
        &mut self,
        value: &str,
        style: &surface::TextStyle,
        width: Option<f32>,
    ) -> (f32, f32) {
        let natural = value.chars().count() as f32 * (style.font_size * 0.6 + style.letter_spacing);
        let line_width = width.map_or(natural, |w| w.min(natural));
        let count = if natural <= line_width + 1e-3 {
            1.
        } else {
            (natural / line_width.max(1.)).ceil().max(1.)
        };
        (line_width, style.line_height_px() * count)
    }
}

fn render(runtime: &mut Runtime<DenseApp>) -> DisplayList {
    runtime.render(480., 240., &mut Metrics).unwrap()
}

fn id(runtime: &Runtime<DenseApp>, key: &str) -> NodeId {
    runtime
        .dom()
        .by_id(key)
        .unwrap_or_else(|| panic!("missing node {key}"))
}

fn node<'a>(runtime: &'a Runtime<DenseApp>, key: &str) -> &'a Node {
    runtime.dom().get(id(runtime, key)).unwrap()
}

fn bounds(runtime: &Runtime<DenseApp>, key: &str) -> Rect {
    runtime.computed().unwrap().nodes[id(runtime, key).index()].bounds
}

fn tap(runtime: &mut Runtime<DenseApp>, x: f32, y: f32) {
    runtime.dispatch(Event::PointerMove { x, y }).unwrap();
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    render(runtime);
}

#[test]
fn desktop_density_gives_32px_footprint_for_32px_faces() {
    let mut runtime = Runtime::new(DenseApp::new(
        ButtonTargetDensity::Desktop,
        ButtonSize::ExtraSmall,
        IconButtonSize::ExtraSmall,
    ))
    .unwrap();
    render(&mut runtime);

    for key in ["btn-a", "btn-b", "icon-a", "icon-b"] {
        let outer = bounds(&runtime, key);
        let face = bounds(&runtime, &format!("{key}-face"));
        assert_eq!(face.height, 32., "{key} face should stay 32px");
        assert_eq!(outer.height, 32., "{key} layout height should be 32px");
    }
    assert_eq!(bounds(&runtime, "icon-a").width, 32.);
    assert_eq!(bounds(&runtime, "icon-b").width, 32.);
}

#[test]
fn desktop_density_preserves_taller_faces_without_clipping() {
    let mut runtime = Runtime::new(DenseApp::new(
        ButtonTargetDensity::Desktop,
        ButtonSize::Small,
        IconButtonSize::Small,
    ))
    .unwrap();
    render(&mut runtime);

    for key in ["btn-a", "btn-b", "icon-a", "icon-b"] {
        let outer = bounds(&runtime, key);
        let face = bounds(&runtime, &format!("{key}-face"));
        assert_eq!(face.height, 40., "{key} Small face should be 40px");
        assert_eq!(
            outer.height, 40.,
            "{key} Small layout height should match face height"
        );
        assert!(!node(&runtime, key).style().clip);
    }

    let mut medium = Runtime::new(DenseApp::new(
        ButtonTargetDensity::Desktop,
        ButtonSize::Medium,
        IconButtonSize::Medium,
    ))
    .unwrap();
    render(&mut medium);
    assert_eq!(bounds(&medium, "btn-a").height, 56.);
    assert_eq!(bounds(&medium, "icon-a").height, 56.);
}

#[test]
fn adjacent_dense_buttons_target_whole_footprint_without_sharing_press() {
    let mut runtime = Runtime::new(DenseApp::new(
        ButtonTargetDensity::Desktop,
        ButtonSize::ExtraSmall,
        IconButtonSize::ExtraSmall,
    ))
    .unwrap();
    render(&mut runtime);

    let a = bounds(&runtime, "btn-a");
    let b = bounds(&runtime, "btn-b");
    let ia = bounds(&runtime, "icon-a");
    let ib = bounds(&runtime, "icon-b");
    assert!(a.x + a.width <= b.x);
    assert!(b.x + b.width <= ia.x);
    assert!(ia.x + ia.width <= ib.x);

    // Press near edges of btn-a and btn-b and icon-a / icon-b.
    tap(&mut runtime, a.x + 1., a.y + 1.);
    tap(&mut runtime, a.x + a.width - 1., a.y + a.height - 1.);
    tap(&mut runtime, b.x + 1., b.y + b.height / 2.);
    tap(&mut runtime, ia.x + 1., ia.y + 1.);
    tap(&mut runtime, ib.x + ib.width - 1., ib.y + ib.height - 1.);
    assert_eq!(
        runtime.app().presses,
        ["btn-a", "btn-a", "btn-b", "icon-a", "icon-b"]
    );
}

#[test]
fn focus_ring_stays_fully_visible_in_dense_row() {
    let mut runtime = Runtime::new(DenseApp::new(
        ButtonTargetDensity::Desktop,
        ButtonSize::ExtraSmall,
        IconButtonSize::ExtraSmall,
    ))
    .unwrap();
    render(&mut runtime);

    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("btn-a"));

    let face = bounds(&runtime, "btn-a-face");
    let focus = bounds(&runtime, "btn-a-focus");
    assert!((focus.width - (face.width + 10.)).abs() <= 0.5);
    assert!((focus.height - (face.height + 10.)).abs() <= 0.5);
    assert!(!node(&runtime, "btn-a").style().clip);

    // Move focus to icon-a and verify its focus ring is also unclipped.
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("icon-a"));
    let icon_face = bounds(&runtime, "icon-a-face");
    let icon_focus = bounds(&runtime, "icon-a-focus");
    assert!((icon_focus.width - (icon_face.width + 10.)).abs() <= 0.5);
    assert!((icon_focus.height - (icon_face.height + 10.)).abs() <= 0.5);
    assert!(!node(&runtime, "icon-a").style().clip);
}

#[test]
fn default_touch_density_matches_existing_button_and_icon_button_exactly() {
    struct CompareApp {
        explicit_touch: bool,
    }
    impl Application for CompareApp {
        type Message = Message;
        fn update(&mut self, _: Message) {}
        fn view(&self) -> View<Message> {
            let theme = Theme::light();
            let icon = VectorIcon::new([[4., 4.], [20., 4.], [12., 20.]]).unwrap();
            let mut opts = ButtonOptions::new("b", "Save", 160.);
            opts.size = ButtonSize::ExtraSmall;
            opts.shape = ButtonShape::Round;
            let icon_opts = IconButtonOptions {
                id: "i",
                name: "Close",
                description: None,
                kind: IconButtonKind::Standard,
                size: IconButtonSize::ExtraSmall,
                width: IconButtonWidth::Default,
                shape: IconButtonShape::Round,
                disabled: false,
            };
            let (btn, ibtn) = if self.explicit_touch {
                (
                    theme
                        .button_with_target_density(
                            opts,
                            ButtonTargetDensity::Touch,
                            Message::Press("b"),
                        )
                        .unwrap(),
                    theme
                        .icon_button_with_target_density(
                            icon_opts,
                            MaterialIcon::Command(&icon),
                            ButtonTargetDensity::Touch,
                            Message::Press("i"),
                        )
                        .unwrap(),
                )
            } else {
                (
                    theme
                        .button_with_options(opts, Message::Press("b"))
                        .unwrap(),
                    theme
                        .icon_button_with_options(
                            icon_opts,
                            MaterialIcon::Command(&icon),
                            Message::Press("i"),
                        )
                        .unwrap(),
                )
            };
            View::new(Node::new(Role::Window, "").styled(Style::row().align(Align::Start)))
                .children([btn, ibtn])
        }
    }

    let mut legacy = Runtime::new(CompareApp {
        explicit_touch: false,
    })
    .unwrap();
    let mut touch = Runtime::new(CompareApp {
        explicit_touch: true,
    })
    .unwrap();
    let dl_a = legacy.render(300., 120., &mut Metrics).unwrap();
    let dl_b = touch.render(300., 120., &mut Metrics).unwrap();

    assert_eq!(legacy.dom().len(), touch.dom().len());
    assert_eq!(dl_a.ops.len(), dl_b.ops.len());
    for (a, b) in dl_a.ops.iter().zip(dl_b.ops.iter()) {
        match (a, b) {
            (
                PaintOp::Quad {
                    rect: ra,
                    color: ca,
                    ..
                },
                PaintOp::Quad {
                    rect: rb,
                    color: cb,
                    ..
                },
            ) => {
                assert_eq!(ra, rb);
                assert_eq!(ca, cb);
            }
            (
                PaintOp::StyledText {
                    rect: ra,
                    text: ta,
                    color: ca,
                    ..
                },
                PaintOp::StyledText {
                    rect: rb,
                    text: tb,
                    color: cb,
                    ..
                },
            ) => {
                assert_eq!(ra, rb);
                assert_eq!(ta, tb);
                assert_eq!(ca, cb);
            }
            _ => {}
        }
    }
    let b_id = legacy.dom().by_id("b").unwrap();
    let i_id = legacy.dom().by_id("i").unwrap();
    assert_eq!(
        legacy.computed().unwrap().nodes[b_id.index()].bounds.height,
        48.
    );
    assert_eq!(
        legacy.computed().unwrap().nodes[i_id.index()].bounds.height,
        48.
    );
}
