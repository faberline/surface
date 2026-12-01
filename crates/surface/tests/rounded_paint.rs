use std::collections::BTreeMap;

use surface::{
    Color, DisplayList, ExtendedDisplayList, ExtendedPaintOp, Insets, InteractionState,
    LayoutEngine, Length, MicroDom, Node, PaintGroupEffect, Role, Style, TextMeasurer,
};

struct Fonts;

impl TextMeasurer for Fonts {
    fn measure(&mut self, _: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (size, size)
    }
}

fn box_style() -> Style {
    Style::column()
        .width(Length::Px(72.))
        .height(Length::Px(30.))
}

fn markers(ops: &[ExtendedPaintOp]) -> Vec<&'static str> {
    ops.iter()
        .filter_map(|op| match op {
            ExtendedPaintOp::BeginRoundedClip { .. } => Some("begin clip"),
            ExtendedPaintOp::EndRoundedClip => Some("end clip"),
            ExtendedPaintOp::BeginOpacityGroup { .. } => Some("begin opacity"),
            ExtendedPaintOp::EndOpacityGroup => Some("end opacity"),
            _ => None,
        })
        .collect()
}

#[test]
fn clip_keeps_shape_bounds_and_wraps_an_existing_effect() {
    let mut dom = MicroDom::new(
        Node::new(Role::Window, "").styled(
            Style::column()
                .width(Length::Px(64.))
                .height(Length::Px(60.))
                .clip(true),
        ),
    );
    let outer = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "")
                .styled(box_style())
                .clip_rounded_paint(28.),
        )
        .unwrap();
    let inner = dom
        .append(
            outer,
            Node::new(Role::Group, "")
                .styled(box_style())
                .clip_rounded_paint(10.),
        )
        .unwrap();
    let art = dom
        .append(
            inner,
            Node::new(Role::Text, "")
                .styled(box_style().background(Color::rgb(0, 0, 0)))
                .text("Artwork"),
        )
        .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 64., 60., &mut Fonts)
        .unwrap();
    let index = layout.paint_order.iter().position(|id| *id == art).unwrap();
    let group = [(index..index + 1, PaintGroupEffect::Opacity(0.5))];
    let display = ExtendedDisplayList::compile_with_paint_groups(
        &dom,
        &layout,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
        None,
        &group,
    );
    let outer_geometry = &layout.nodes[outer.index()];
    assert_ne!(outer_geometry.bounds, outer_geometry.clip);
    assert_eq!(
        display.ops()[0],
        ExtendedPaintOp::BeginRoundedClip {
            rect: outer_geometry.bounds,
            clip: outer_geometry.clip,
            radius: 28.,
        }
    );
    assert_eq!(
        markers(display.ops()),
        [
            "begin clip",
            "begin clip",
            "begin opacity",
            "end opacity",
            "end clip",
            "end clip",
        ]
    );
}

#[test]
fn fixed_content_leaves_the_scope_and_legacy_retains_its_draws() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let mask = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "")
                .styled(box_style())
                .clip_rounded_paint(12.),
        )
        .unwrap();
    let paint = box_style().background(Color::rgb(0, 0, 0));
    dom.append(mask, Node::new(Role::Group, "").styled(paint.clone()))
        .unwrap();
    dom.append(
        mask,
        Node::new(Role::Group, "").styled(paint.fixed(Insets::default())),
    )
    .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 100., 80., &mut Fonts)
        .unwrap();
    let display = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &layout,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    assert!(matches!(
        display.ops(),
        [
            ExtendedPaintOp::BeginRoundedClip { .. },
            ExtendedPaintOp::Legacy(_),
            ExtendedPaintOp::EndRoundedClip,
            ExtendedPaintOp::Legacy(_)
        ]
    ));
    let legacy = DisplayList::compile(&dom, &layout, None);
    let draws: Vec<_> = display
        .ops()
        .iter()
        .filter_map(|op| match op {
            ExtendedPaintOp::Legacy(draw) => Some(draw.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(legacy.ops, draws);
}

#[test]
fn descendant_clip_excludes_owner_and_one_direct_decorator_subtree() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let owner = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "")
                .styled(box_style().background(Color::rgb(200, 0, 0)))
                .clip_rounded_descendant_paint(12., Some("decorator")),
        )
        .unwrap();
    let content = dom
        .append(
            owner,
            Node::new(Role::Group, "")
                .styled(box_style().background(Color::rgb(0, 200, 0)))
                .clip_rounded_paint(5.),
        )
        .unwrap();
    dom.append(
        content,
        Node::new(Role::Group, "").styled(box_style().background(Color::rgb(0, 0, 200))),
    )
    .unwrap();
    let decorator = dom
        .append(
            owner,
            Node::new(Role::Group, "")
                .id("decorator")
                .styled(box_style().background(Color::rgb(200, 200, 0))),
        )
        .unwrap();
    dom.append(
        decorator,
        Node::new(Role::Group, "").styled(box_style().background(Color::rgb(200, 0, 200))),
    )
    .unwrap();
    dom.append(
        owner,
        Node::new(Role::Group, "").styled(
            box_style()
                .background(Color::rgb(0, 200, 200))
                .fixed(Insets::default()),
        ),
    )
    .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 400., 300., &mut Fonts)
        .unwrap();
    let display = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &layout,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    let mut depth = 0;
    let mut observations = BTreeMap::new();
    for op in display.ops() {
        match op {
            ExtendedPaintOp::BeginRoundedClip { .. } => depth += 1,
            ExtendedPaintOp::EndRoundedClip => depth -= 1,
            ExtendedPaintOp::Legacy(
                surface::PaintOp::Quad { color, .. } | surface::PaintOp::Shape { color, .. },
            ) => {
                observations.insert((color.0, color.1, color.2), depth);
            }
            _ => {}
        }
    }
    assert_eq!(depth, 0);
    assert_eq!(observations[&(200, 0, 0)], 0);
    assert_eq!(observations[&(0, 200, 0)], 2);
    assert_eq!(observations[&(0, 0, 200)], 2);
    assert_eq!(observations[&(200, 200, 0)], 0);
    assert_eq!(observations[&(200, 0, 200)], 0);
    assert_eq!(observations[&(0, 200, 200)], 0);
}

#[test]
fn descendant_exception_does_not_skip_a_matching_grandchild() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let owner = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "")
                .styled(box_style())
                .clip_rounded_descendant_paint(12., Some("decorator")),
        )
        .unwrap();
    let child = dom
        .append(owner, Node::new(Role::Group, "").styled(box_style()))
        .unwrap();
    let artwork = dom
        .append(
            child,
            Node::new(Role::Group, "")
                .id("decorator")
                .styled(box_style().background(Color::rgb(1, 2, 3))),
        )
        .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 300., 300., &mut Fonts)
        .unwrap();
    let i = layout
        .paint_order
        .iter()
        .position(|id| *id == artwork)
        .unwrap();
    let display = ExtendedDisplayList::compile_with_paint_groups(
        &dom,
        &layout,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
        None,
        &[(i..i + 1, PaintGroupEffect::Opacity(0.5))],
    );
    assert_eq!(
        markers(display.ops()),
        ["begin clip", "begin opacity", "end opacity", "end clip"]
    );
}

#[test]
fn descendant_mode_composes_with_owner_clip() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let owner = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "")
                .styled(box_style().background(Color::rgb(11, 22, 33)))
                .clip_rounded_paint(20.)
                .clip_rounded_descendant_paint(8., Some("state")),
        )
        .unwrap();
    dom.append(
        owner,
        Node::new(Role::Group, "").styled(box_style().background(Color::rgb(44, 55, 66))),
    )
    .unwrap();
    dom.append(
        owner,
        Node::new(Role::Group, "")
            .id("state")
            .styled(box_style().background(Color::rgb(77, 88, 99))),
    )
    .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 300., 300., &mut Fonts)
        .unwrap();
    let display = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &layout,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    let mut depth = 0;
    let mut observed = BTreeMap::new();
    for op in display.ops() {
        match op {
            ExtendedPaintOp::BeginRoundedClip { .. } => depth += 1,
            ExtendedPaintOp::EndRoundedClip => depth -= 1,
            ExtendedPaintOp::Legacy(
                surface::PaintOp::Quad { color, .. } | surface::PaintOp::Shape { color, .. },
            ) => {
                observed.insert((color.0, color.1, color.2), depth);
            }
            _ => {}
        }
    }
    assert_eq!(depth, 0);
    assert_eq!(observed[&(11, 22, 33)], 1);
    assert_eq!(observed[&(44, 55, 66)], 2);
    assert_eq!(observed[&(77, 88, 99)], 1);
}
