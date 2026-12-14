use std::collections::BTreeMap;

use surface::{
    BoxShadow, Color, Corners, Display, DisplayList, Edges, ExtendedDisplayList, FillContour,
    InteractionState, LayoutEngine, Length, MicroDom, Node, PaintOp, Rect, Role, Style,
    TextMeasurer,
};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size)
    }
}

fn compile(dom: &MicroDom, w: f32, h: f32) -> DisplayList {
    let mut engine = LayoutEngine::default();
    let computed = engine.compute(dom, w, h, &mut FixedMetrics).unwrap();
    DisplayList::compile(dom, &computed, None)
}

#[test]
fn text_inset_uses_effective_padding_and_border_edges() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    dom.append(
        dom.root(),
        Node::new(Role::Text, "Label").text("Hello").styled(
            Style::default()
                .width(Length::Px(120.))
                .height(Length::Px(60.))
                .padding(99.)
                .padding_edges(Edges::new(4., 6., 8., 10.))
                .border_edges(Edges::new(1., 2., 3., 4.), Color::rgb(10, 20, 30)),
        ),
    )
    .unwrap();

    let dl = compile(&dom, 200., 100.);
    let text_op = dl
        .ops
        .iter()
        .find_map(|op| match op {
            PaintOp::Text { rect, clip, .. } => Some((*rect, *clip)),
            _ => None,
        })
        .expect("text op present");
    let expected = Rect::new(
        4. + 1.,
        6. + 2.,
        120. - (4. + 1.) - (8. + 3.),
        60. - (6. + 2.) - (10. + 4.),
    );
    assert_eq!(text_op.0, expected);
    assert_eq!(text_op.1, expected);

    // Legacy border_width still does not inset text.
    let mut legacy = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    legacy
        .append(
            legacy.root(),
            Node::new(Role::Text, "Label").text("Hello").styled(
                Style::default()
                    .width(Length::Px(120.))
                    .height(Length::Px(60.))
                    .padding(6.)
                    .border(5., Color::rgb(10, 20, 30)),
            ),
        )
        .unwrap();
    let legacy_dl = compile(&legacy, 200., 100.);
    let legacy_rect = legacy_dl
        .ops
        .iter()
        .find_map(|op| match op {
            PaintOp::Text { rect, .. } => Some(*rect),
            _ => None,
        })
        .expect("legacy text op present");
    assert_eq!(legacy_rect, Rect::new(6., 6., 108., 48.));

    // Explicit all-zero padding_edges overrides legacy padding on text inset too.
    let mut zero_pad = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    zero_pad
        .append(
            zero_pad.root(),
            Node::new(Role::Text, "Label").text("Hello").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(40.))
                    .padding(20.)
                    .padding_edges(Edges::default()),
            ),
        )
        .unwrap();
    let zero_dl = compile(&zero_pad, 200., 100.);
    let zero_rect = zero_dl
        .ops
        .iter()
        .find_map(|op| match op {
            PaintOp::Text { rect, .. } => Some(*rect),
            _ => None,
        })
        .expect("zero-pad text op present");
    assert_eq!(zero_rect, Rect::new(0., 0., 100., 40.));
}

#[test]
fn border_edges_paints_exact_quad_strips() {
    let border_color = Color::rgb(200, 100, 50);

    // Unequal 4-edge border emits 4 non-overlapping Quad strips.
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    dom.append(
        dom.root(),
        Node::new(Role::Group, "Box").styled(
            Style::default()
                .width(Length::Px(100.))
                .height(Length::Px(50.))
                .border_edges(Edges::new(1., 2., 3., 4.), border_color),
        ),
    )
    .unwrap();
    let dl = compile(&dom, 200., 100.);
    let rects: Vec<Rect> = dl
        .ops
        .iter()
        .filter_map(|op| match op {
            PaintOp::Quad {
                rect,
                radius,
                color,
                ..
            } if *color == border_color && *radius == 0. => Some(*rect),
            _ => None,
        })
        .collect();
    assert_eq!(
        rects,
        vec![
            Rect::new(0., 0., 100., 2.),  // top
            Rect::new(0., 46., 100., 4.), // bottom
            Rect::new(0., 2., 1., 44.),   // left
            Rect::new(97., 2., 3., 44.),  // right
        ]
    );
    assert_eq!(dl.ops.len(), 4);

    // Single non-zero edge emits exactly one Quad.
    let mut bottom_only = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    bottom_only
        .append(
            bottom_only.root(),
            Node::new(Role::Group, "Divider").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(50.))
                    .border_edges(Edges::new(0., 0., 0., 2.), border_color),
            ),
        )
        .unwrap();
    let bottom_dl = compile(&bottom_only, 200., 100.);
    assert_eq!(
        bottom_dl.ops,
        vec![PaintOp::Quad {
            rect: Rect::new(0., 48., 100., 2.),
            clip: Rect::new(0., 0., 200., 100.),
            radius: 0.,
            color: border_color,
        }]
    );

    // Explicit zero border_edges wins over legacy border_width.
    let mut zero_edges = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    zero_edges
        .append(
            zero_edges.root(),
            Node::new(Role::Group, "NoBorder").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(50.))
                    .border(5., border_color)
                    .border_edges(Edges::default(), border_color),
            ),
        )
        .unwrap();
    assert!(compile(&zero_edges, 200., 100.).ops.is_empty());

    // Equal edges + radius uses the rounded outline stroke path.
    let mut rounded_equal = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    rounded_equal
        .append(
            rounded_equal.root(),
            Node::new(Role::Group, "Rounded").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(50.))
                    .radius(8.)
                    .border_edges(Edges::all(2.), border_color),
            ),
        )
        .unwrap();
    let rounded_dl = compile(&rounded_equal, 200., 100.);
    assert_eq!(
        rounded_dl.ops,
        vec![PaintOp::Stroke {
            rect: Rect::new(0., 0., 100., 50.),
            clip: Rect::new(0., 0., 200., 100.),
            radius: 8.,
            width: 2.,
            color: border_color,
        }]
    );

    // Equal edges + non-uniform corners uses StrokeRoundedQuad.
    let mut corners_equal = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    corners_equal
        .append(
            corners_equal.root(),
            Node::new(Role::Group, "Corners").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(50.))
                    .corners(Corners::top(6.))
                    .border_edges(Edges::all(2.), border_color),
            ),
        )
        .unwrap();
    let corners_dl = compile(&corners_equal, 200., 100.);
    assert_eq!(
        corners_dl.ops,
        vec![PaintOp::ShapeStroke {
            rect: Rect::new(0., 0., 100., 50.),
            clip: Rect::new(0., 0., 200., 100.),
            corners: Corners::top(6.),
            width: 2.,
            color: border_color,
        }]
    );

    // Unequal edges with radius paint square strips.
    let mut rounded_unequal =
        MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    rounded_unequal
        .append(
            rounded_unequal.root(),
            Node::new(Role::Group, "UnequalRounded").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(50.))
                    .radius(8.)
                    .border_edges(Edges::new(1., 2., 3., 4.), border_color),
            ),
        )
        .unwrap();
    let unequal_dl = compile(&rounded_unequal, 200., 100.);
    assert_eq!(unequal_dl.ops.len(), 4);
    assert!(unequal_dl
        .ops
        .iter()
        .all(|op| matches!(op, PaintOp::Quad { radius, .. } if *radius == 0.)));
}

#[test]
fn display_none_emits_zero_paint_ops() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let hidden = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Hidden")
                .box_shadows([
                    BoxShadow {
                        offset_x: 0.,
                        offset_y: 4.,
                        blur: 8.,
                        spread: 0.,
                        color: Color(0, 0, 0, 64),
                    },
                    BoxShadow {
                        offset_x: 0.,
                        offset_y: 0.,
                        blur: 0.,
                        spread: 0.,
                        color: Color::TRANSPARENT,
                    },
                ])
                .fill_contour(
                    FillContour::new([[0., 0.], [10., 0.], [5., 10.]], Color::rgb(1, 2, 3))
                        .unwrap(),
                )
                .styled(
                    Style::default()
                        .display(Display::None)
                        .width(Length::Px(100.))
                        .height(Length::Px(60.))
                        .background(Color::rgb(200, 50, 50))
                        .border_edges(Edges::all(2.), Color::rgb(10, 10, 10)),
                ),
        )
        .unwrap();
    dom.append(
        hidden,
        Node::new(Role::Text, "ChildText")
            .text("Should not paint")
            .styled(Style::default().foreground(Color::rgb(0, 0, 0))),
    )
    .unwrap();
    dom.append(
        hidden,
        Node::new(Role::Group, "FixedChild").styled(
            Style::default()
                .fixed(surface::Insets::all(10.))
                .width(Length::Px(40.))
                .height(Length::Px(40.))
                .background(Color::rgb(50, 200, 50)),
        ),
    )
    .unwrap();

    let mut engine = LayoutEngine::default();
    let computed = engine.compute(&dom, 200., 200., &mut FixedMetrics).unwrap();
    let dl = DisplayList::compile(&dom, &computed, None);
    assert!(
        dl.ops.is_empty(),
        "Display::None must emit zero ops: {dl:?}"
    );

    let ext = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    assert!(
        ext.ops().is_empty(),
        "Display::None must emit zero extended ops: {ext:?}"
    );
}

#[test]
fn explicit_defaults_match_legacy_display_list() {
    let build = |explicit_defaults: bool| {
        let mut root_style = Style::column()
            .padding(8.)
            .background(Color::rgb(250, 250, 250));
        let mut child_style = Style::default()
            .width(Length::Px(100.))
            .height(Length::Px(40.))
            .background(Color::rgb(220, 220, 240))
            .border(2., Color::rgb(40, 40, 60))
            .radius(4.)
            .padding(6.);
        if explicit_defaults {
            root_style = root_style.display(Display::Flex).margin(Edges::default());
            child_style = child_style
                .display(Display::Flex)
                .margin(Edges::default())
                .shrink(0.);
        }
        let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(root_style));
        dom.append(
            dom.root(),
            Node::new(Role::Text, "Label")
                .text("Legacy")
                .styled(child_style),
        )
        .unwrap();
        compile(&dom, 200., 100.)
    };

    assert_eq!(build(false), build(true));
}
