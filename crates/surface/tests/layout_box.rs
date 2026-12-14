use surface::{
    Align, Color, Display, Edges, LayoutEngine, LayoutError, Length, MicroDom, Node, Rect, Role,
    Style, TextMeasurer,
};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size)
    }
}

fn layout(dom: &MicroDom, w: f32, h: f32) -> surface::ComputedDom {
    let mut engine = LayoutEngine::default();
    engine
        .compute(dom, w, h, &mut FixedMetrics)
        .expect("layout succeeds")
}

#[test]
fn margin_rects() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::row()));
    let a = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "A").styled(
                Style::default()
                    .width(Length::Px(40.))
                    .height(Length::Px(20.))
                    .margin(Edges::new(4., 8., 12., 16.)),
            ),
        )
        .unwrap();
    let b = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "B").styled(
                Style::default()
                    .width(Length::Px(30.))
                    .height(Length::Px(20.))
                    .margin(Edges::new(5., 10., 0., 0.)),
            ),
        )
        .unwrap();

    let computed = layout(&dom, 200., 100.);
    assert_eq!(
        computed.nodes[a.index()].bounds,
        Rect::new(4., 8., 40., 20.)
    );
    assert_eq!(
        computed.nodes[b.index()].bounds,
        Rect::new(4. + 40. + 12. + 5., 10., 30., 20.)
    );

    // Column stacking honors top and bottom margins.
    let mut col = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let c1 = col
        .append(
            col.root(),
            Node::new(Role::Group, "C1").styled(
                Style::default()
                    .width(Length::Px(40.))
                    .height(Length::Px(20.))
                    .margin(Edges::new(4., 8., 12., 16.)),
            ),
        )
        .unwrap();
    let c2 = col
        .append(
            col.root(),
            Node::new(Role::Group, "C2").styled(
                Style::default()
                    .width(Length::Px(40.))
                    .height(Length::Px(15.))
                    .margin(Edges::new(2., 6., 0., 0.)),
            ),
        )
        .unwrap();

    let computed_col = layout(&col, 200., 100.);
    assert_eq!(
        computed_col.nodes[c1.index()].bounds,
        Rect::new(4., 8., 40., 20.)
    );
    assert_eq!(
        computed_col.nodes[c2.index()].bounds,
        Rect::new(2., 8. + 20. + 16. + 6., 40., 15.)
    );
}

#[test]
fn padding_edges_rects() {
    let mut dom =
        MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column().align(Align::Start)));
    let box_id = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Box").styled(
                Style::column()
                    .padding(99.)
                    .padding_edges(Edges::new(5., 10., 15., 20.)),
            ),
        )
        .unwrap();
    let child = dom
        .append(
            box_id,
            Node::new(Role::Group, "Child").styled(
                Style::default()
                    .width(Length::Px(40.))
                    .height(Length::Px(20.)),
            ),
        )
        .unwrap();

    let computed = layout(&dom, 200., 200.);
    assert_eq!(
        computed.nodes[box_id.index()].bounds,
        Rect::new(0., 0., 5. + 40. + 15., 10. + 20. + 20.)
    );
    assert_eq!(
        computed.nodes[child.index()].bounds,
        Rect::new(5., 10., 40., 20.)
    );

    // Explicit all-zero padding_edges still overrides legacy padding.
    let mut zero_dom =
        MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column().align(Align::Start)));
    let zero_box = zero_dom
        .append(
            zero_dom.root(),
            Node::new(Role::Group, "ZeroBox")
                .styled(Style::column().padding(50.).padding_edges(Edges::default())),
        )
        .unwrap();
    let zero_child = zero_dom
        .append(
            zero_box,
            Node::new(Role::Group, "Child").styled(
                Style::default()
                    .width(Length::Px(30.))
                    .height(Length::Px(12.)),
            ),
        )
        .unwrap();

    let computed_zero = layout(&zero_dom, 200., 200.);
    assert_eq!(
        computed_zero.nodes[zero_box.index()].bounds,
        Rect::new(0., 0., 30., 12.)
    );
    assert_eq!(
        computed_zero.nodes[zero_child.index()].bounds,
        Rect::new(0., 0., 30., 12.)
    );
}

#[test]
fn border_edges_rects() {
    let mut dom =
        MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column().align(Align::Start)));
    let box_id = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Box").styled(
                Style::column()
                    .padding_edges(Edges::new(1., 3., 5., 7.))
                    .border_edges(Edges::new(2., 4., 6., 8.), Color::rgb(10, 20, 30)),
            ),
        )
        .unwrap();
    let child = dom
        .append(
            box_id,
            Node::new(Role::Group, "Child").styled(
                Style::default()
                    .width(Length::Px(40.))
                    .height(Length::Px(20.)),
            ),
        )
        .unwrap();

    let computed = layout(&dom, 200., 200.);
    assert_eq!(
        computed.nodes[box_id.index()].bounds,
        Rect::new(0., 0., 2. + 1. + 40. + 5. + 6., 4. + 3. + 20. + 7. + 8.)
    );
    assert_eq!(
        computed.nodes[child.index()].bounds,
        Rect::new(3., 7., 40., 20.)
    );
}

#[test]
fn legacy_border_width_takes_no_space() {
    let mut dom =
        MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column().align(Align::Start)));
    let box_id = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Box")
                .styled(Style::column().border(6., Color::rgb(10, 20, 30))),
        )
        .unwrap();
    let child = dom
        .append(
            box_id,
            Node::new(Role::Group, "Child").styled(
                Style::default()
                    .width(Length::Px(40.))
                    .height(Length::Px(20.)),
            ),
        )
        .unwrap();

    let computed = layout(&dom, 200., 200.);
    assert_eq!(
        computed.nodes[box_id.index()].bounds,
        Rect::new(0., 0., 40., 20.)
    );
    assert_eq!(
        computed.nodes[child.index()].bounds,
        Rect::new(0., 0., 40., 20.)
    );
}

#[test]
fn shrink_default_overflows() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::row()));
    let a = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "A").styled(
                Style::default()
                    .width(Length::Px(80.))
                    .height(Length::Px(20.)),
            ),
        )
        .unwrap();
    let b = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "B").styled(
                Style::default()
                    .width(Length::Px(80.))
                    .height(Length::Px(20.)),
            ),
        )
        .unwrap();

    let computed = layout(&dom, 100., 40.);
    assert_eq!(
        computed.nodes[a.index()].bounds,
        Rect::new(0., 0., 80., 20.)
    );
    assert_eq!(
        computed.nodes[b.index()].bounds,
        Rect::new(80., 0., 80., 20.)
    );
}

#[test]
fn shrink_one_shares_overflow() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::row()));
    let a = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "A").styled(
                Style::default()
                    .width(Length::Px(80.))
                    .height(Length::Px(20.))
                    .shrink(1.),
            ),
        )
        .unwrap();
    let b = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "B").styled(
                Style::default()
                    .width(Length::Px(80.))
                    .height(Length::Px(20.))
                    .shrink(1.),
            ),
        )
        .unwrap();

    let computed = layout(&dom, 100., 40.);
    assert_eq!(
        computed.nodes[a.index()].bounds,
        Rect::new(0., 0., 50., 20.)
    );
    assert_eq!(
        computed.nodes[b.index()].bounds,
        Rect::new(50., 0., 50., 20.)
    );

    // Weighted shrink splits 60px overflow 1:3 (15px vs 45px).
    let mut weighted = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::row()));
    let w1 = weighted
        .append(
            weighted.root(),
            Node::new(Role::Group, "W1").styled(
                Style::default()
                    .width(Length::Px(80.))
                    .height(Length::Px(20.))
                    .shrink(1.),
            ),
        )
        .unwrap();
    let w2 = weighted
        .append(
            weighted.root(),
            Node::new(Role::Group, "W2").styled(
                Style::default()
                    .width(Length::Px(80.))
                    .height(Length::Px(20.))
                    .shrink(3.),
            ),
        )
        .unwrap();
    let computed_w = layout(&weighted, 100., 40.);
    assert_eq!(
        computed_w.nodes[w1.index()].bounds,
        Rect::new(0., 0., 65., 20.)
    );
    assert_eq!(
        computed_w.nodes[w2.index()].bounds,
        Rect::new(65., 0., 35., 20.)
    );
}

#[test]
fn space_between_around_evenly() {
    let run = |justify: Align| {
        let mut dom =
            MicroDom::new(Node::new(Role::Window, "Root").styled(Style::row().justify(justify)));
        let ids: Vec<_> = (0..3)
            .map(|i| {
                dom.append(
                    dom.root(),
                    Node::new(Role::Group, format!("C{i}")).styled(
                        Style::default()
                            .width(Length::Px(20.))
                            .height(Length::Px(10.)),
                    ),
                )
                .unwrap()
            })
            .collect();
        let computed = layout(&dom, 120., 40.);
        ids.into_iter()
            .map(|id| computed.nodes[id.index()].bounds.x)
            .collect::<Vec<_>>()
    };

    assert_eq!(run(Align::SpaceBetween), vec![0., 50., 100.]);
    assert_eq!(run(Align::SpaceAround), vec![10., 50., 90.]);
    assert_eq!(run(Align::SpaceEvenly), vec![15., 50., 85.]);
}

#[test]
fn align_self_overrides_align() {
    let mut dom =
        MicroDom::new(Node::new(Role::Window, "Root").styled(Style::row().align(Align::Start)));
    let inherited = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Inherited").styled(
                Style::default()
                    .width(Length::Px(20.))
                    .height(Length::Px(20.)),
            ),
        )
        .unwrap();
    let centered = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Centered").styled(
                Style::default()
                    .width(Length::Px(20.))
                    .height(Length::Px(20.))
                    .align_self(Align::Center),
            ),
        )
        .unwrap();
    let ended = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Ended").styled(
                Style::default()
                    .width(Length::Px(20.))
                    .height(Length::Px(20.))
                    .align_self(Align::End),
            ),
        )
        .unwrap();
    let stretched = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Stretched").styled(
                Style::default()
                    .width(Length::Px(20.))
                    .align_self(Align::Stretch),
            ),
        )
        .unwrap();

    let computed = layout(&dom, 100., 100.);
    assert_eq!(
        computed.nodes[inherited.index()].bounds,
        Rect::new(0., 0., 20., 20.)
    );
    assert_eq!(
        computed.nodes[centered.index()].bounds,
        Rect::new(20., 40., 20., 20.)
    );
    assert_eq!(
        computed.nodes[ended.index()].bounds,
        Rect::new(40., 80., 20., 20.)
    );
    assert_eq!(
        computed.nodes[stretched.index()].bounds,
        Rect::new(60., 0., 20., 100.)
    );
}

#[test]
fn display_block_and_none() {
    // Display::Block stacks children vertically even if direction is Row.
    let mut dom =
        MicroDom::new(Node::new(Role::Window, "Root").styled(Style::row().display(Display::Block)));
    let first = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "First").styled(
                Style::default()
                    .width(Length::Px(60.))
                    .height(Length::Px(20.)),
            ),
        )
        .unwrap();
    let hidden = dom
        .append(
            dom.root(),
            Node::new(Role::Button, "Hidden").styled(
                Style::default()
                    .display(Display::None)
                    .width(Length::Px(80.))
                    .height(Length::Px(50.)),
            ),
        )
        .unwrap();
    let hidden_fixed = dom
        .append(
            hidden,
            Node::new(Role::Button, "HiddenFixed").styled(
                Style::default()
                    .fixed(surface::Insets {
                        left: Length::Px(10.),
                        top: Length::Px(10.),
                        right: Length::Auto,
                        bottom: Length::Auto,
                    })
                    .width(Length::Px(40.))
                    .height(Length::Px(40.)),
            ),
        )
        .unwrap();
    let second = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Second").styled(
                Style::default()
                    .width(Length::Px(40.))
                    .height(Length::Px(30.)),
            ),
        )
        .unwrap();
    let fill = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Fill").styled(Style::default().height(Length::Px(15.))),
        )
        .unwrap();

    let computed = layout(&dom, 200., 200.);
    assert_eq!(
        computed.nodes[first.index()].bounds,
        Rect::new(0., 0., 60., 20.)
    );
    assert_eq!(computed.nodes[hidden.index()].bounds, Rect::default());
    assert_eq!(computed.nodes[hidden.index()].clip, Rect::default());
    assert_eq!(computed.nodes[hidden_fixed.index()].bounds, Rect::default());
    assert_eq!(computed.nodes[hidden_fixed.index()].clip, Rect::default());
    assert_eq!(
        computed.nodes[second.index()].bounds,
        Rect::new(0., 20., 40., 30.)
    );
    assert_eq!(
        computed.nodes[fill.index()].bounds,
        Rect::new(0., 50., 200., 15.)
    );
    // Display::None node and its descendants are not hit-testable.
    assert_eq!(computed.hit_test(&dom, 20., 20.), None);
    assert_eq!(computed.hit_test(&dom, 15., 15.), None);
}

#[test]
fn defaults_match_legacy_layout() {
    let build = |explicit_defaults: bool| {
        let mut root_style = Style::row().padding(8.).gap(6.).align(Align::Center);
        let mut child_style = Style::default()
            .width(Length::Px(50.))
            .height(Length::Px(24.))
            .border(2., Color::rgb(1, 2, 3));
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
            Node::new(Role::Group, "A").styled(child_style.clone()),
        )
        .unwrap();
        dom.append(dom.root(), Node::new(Role::Group, "B").styled(child_style))
            .unwrap();
        layout(&dom, 200., 100.)
    };

    assert_eq!(build(false), build(true));
}

#[test]
fn new_fields_json_omitted_when_default_and_round_trip() {
    let default_json = serde_json::to_string(&Style::default()).unwrap();
    for key in [
        "\"display\"",
        "\"margin\"",
        "\"padding_edges\"",
        "\"border_edges\"",
        "\"shrink\"",
        "\"align_self\"",
    ] {
        assert!(
            !default_json.contains(key),
            "default Style JSON must omit {key}: {default_json}"
        );
    }

    let styled = Style::row()
        .display(Display::Block)
        .margin(Edges::new(1., 2., 3., 4.))
        .padding_edges(Edges::new(5., 6., 7., 8.))
        .border_edges(Edges::new(1., 0., 2., 0.), Color::rgb(9, 8, 7))
        .shrink(2.5)
        .justify(Align::SpaceEvenly)
        .align_self(Align::End);
    let json = serde_json::to_string(&styled).unwrap();
    let round_trip: Style = serde_json::from_str(&json).unwrap();
    assert_eq!(round_trip, styled);

    let legacy_round_trip: Style = serde_json::from_str(&default_json).unwrap();
    assert_eq!(legacy_round_trip, Style::default());
}

#[test]
fn invalid_new_fields_return_errors() {
    let cases = [
        Style::default().margin(Edges::new(-1., 0., 0., 0.)),
        Style::default().margin(Edges::new(0., f32::NAN, 0., 0.)),
        Style::default().margin(Edges::new(0., 0., f32::INFINITY, 0.)),
        Style::default().padding_edges(Edges::new(0., 0., 0., -2.)),
        Style::default().padding_edges(Edges::new(f32::NAN, 0., 0., 0.)),
        Style::default().border_edges(Edges::new(0., -0.5, 0., 0.), Color::rgb(1, 1, 1)),
        Style::default().border_edges(Edges::new(0., 0., f32::NAN, 0.), Color::rgb(1, 1, 1)),
        Style::default().shrink(-1.),
        Style::default().shrink(f32::NAN),
        Style::default().shrink(f32::INFINITY),
        Style::default().align(Align::SpaceBetween),
        Style::default().align(Align::SpaceAround),
        Style::default().align(Align::SpaceEvenly),
        Style::default().align_self(Align::SpaceBetween),
        Style::default().align_self(Align::SpaceAround),
        Style::default().align_self(Align::SpaceEvenly),
    ];

    for (idx, bad) in cases.into_iter().enumerate() {
        let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::row()));
        let child = dom
            .append(dom.root(), Node::new(Role::Group, "Bad").styled(bad))
            .unwrap();
        let mut engine = LayoutEngine::default();
        let err = engine.compute(&dom, 200., 100., &mut FixedMetrics);
        assert!(
            matches!(err, Err(LayoutError::InvalidStyle(i)) if i == child.index()),
            "case {idx} must return InvalidStyle({}), got {err:?}",
            child.index()
        );
    }
}

#[test]
fn retained_engine_updates_on_new_field_change() {
    let build = |root_style: Style, a_style: Style, b_style: Style| {
        let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(root_style));
        let a = dom
            .append(dom.root(), Node::new(Role::Group, "A").styled(a_style))
            .unwrap();
        let b = dom
            .append(dom.root(), Node::new(Role::Group, "B").styled(b_style))
            .unwrap();
        (dom, a, b)
    };
    let mut engine = LayoutEngine::default();
    let base_root = Style::row().align(Align::Start);
    let base_item = Style::default()
        .width(Length::Px(80.))
        .height(Length::Px(20.));

    // Frame 1: initial default (overflows 100px).
    let (dom1, a, b) = build(base_root.clone(), base_item.clone(), base_item.clone());
    let f1 = engine
        .compute(&dom1, 100., 100., &mut FixedMetrics)
        .unwrap();
    assert_eq!(f1.nodes[a.index()].bounds, Rect::new(0., 0., 80., 20.));
    assert_eq!(f1.nodes[b.index()].bounds, Rect::new(80., 0., 80., 20.));

    // Frame 2: enable shrink + margin + align_self on retained nodes (same topology).
    let (dom2, a, b) = build(
        base_root.clone(),
        base_item
            .clone()
            .shrink(1.)
            .margin(Edges::new(10., 0., 0., 0.)),
        base_item.clone().shrink(1.).align_self(Align::End),
    );
    let f2 = engine
        .compute(&dom2, 100., 100., &mut FixedMetrics)
        .unwrap();
    assert_eq!(f2.nodes[a.index()].bounds, Rect::new(10., 0., 45., 20.));
    assert_eq!(f2.nodes[b.index()].bounds, Rect::new(55., 80., 45., 20.));

    // Frame 3: hide `a` via Display::None.
    let (dom3, a, b) = build(
        base_root.clone(),
        base_item.clone().display(Display::None),
        base_item.clone().shrink(1.).align_self(Align::End),
    );
    let f3 = engine
        .compute(&dom3, 100., 100., &mut FixedMetrics)
        .unwrap();
    assert_eq!(f3.nodes[a.index()].bounds, Rect::default());
    assert_eq!(f3.nodes[b.index()].bounds, Rect::new(0., 80., 80., 20.));

    // Frame 4: switch root to Display::Block and restore `a`.
    let (dom4, a, b) = build(
        base_root.display(Display::Block),
        base_item.clone(),
        base_item,
    );
    let f4 = engine
        .compute(&dom4, 100., 100., &mut FixedMetrics)
        .unwrap();
    assert_eq!(f4.nodes[a.index()].bounds, Rect::new(0., 0., 80., 20.));
    assert_eq!(f4.nodes[b.index()].bounds, Rect::new(0., 20., 80., 20.));
}
