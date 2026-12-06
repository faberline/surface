use std::collections::BTreeMap;

use surface::{
    Color, Corners, DisplayList, ExtendedDisplayList, ExtendedPaintOp, Insets, InteractionState,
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

#[test]
fn per_corner_clip_wraps_text_but_fixed_layer_bypasses_it() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let mask = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "")
                .styled(box_style())
                .clip_rounded_paint_corners(Corners::start(12.)),
        )
        .unwrap();
    let paint = box_style().background(Color::rgb(0, 0, 0));
    dom.append(
        mask,
        Node::new(Role::Text, "text")
            .text("Artwork")
            .styled(paint.clone()),
    )
    .unwrap();
    dom.append(
        mask,
        Node::new(Role::Group, "fixed").styled(paint.fixed(Insets::default())),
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
    assert_eq!(
        markers(display.ops()),
        ["begin clip", "begin clip", "end clip", "end clip"]
    );
    let fixed = display
        .ops()
        .iter()
        .rposition(|op| matches!(op, ExtendedPaintOp::Legacy(_)))
        .unwrap();
    let last_end = display
        .ops()
        .iter()
        .rposition(|op| matches!(op, ExtendedPaintOp::EndRoundedClip))
        .unwrap();
    assert!(fixed > last_end);
    let json = serde_json::to_value(dom.get(mask).unwrap()).unwrap();
    assert!(json.get("rounded_paint_corners").is_none());
}

#[test]
fn descendant_presented_outline_follows_focus_press_and_intermediate_without_clipping_owner_or_fixed(
) {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let owner = dom
        .append(
            dom.root(),
            Node::new(Role::Button, "owner")
                .styled(
                    box_style()
                        .corners(Corners::all(4.))
                        .background(Color::rgb(200, 0, 0)),
                )
                .focus_color(Color::rgb(0, 0, 200))
                .interaction_corners(None, Some(Corners::all(12.)), Some(Corners::all(8.)))
                .clip_descendants_to_presented_corners(),
        )
        .unwrap();
    dom.append(
        owner,
        Node::new(Role::Text, "child")
            .text("Text")
            .styled(box_style().background(Color::rgb(0, 200, 0))),
    )
    .unwrap();
    dom.append(
        owner,
        Node::new(Role::Group, "fixed").styled(
            box_style()
                .background(Color::rgb(200, 200, 0))
                .fixed(Insets::default()),
        ),
    )
    .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 200., 120., &mut Fonts)
        .unwrap();
    let check = |dom: &MicroDom, focus, interaction, expected: f32| {
        let display = ExtendedDisplayList::compile_with_interaction(
            dom,
            &layout,
            focus,
            &BTreeMap::new(),
            interaction,
        );
        let mut depth = 0;
        let mut observed = BTreeMap::new();
        let mut radii = Vec::new();
        let mut strokes = Vec::new();
        for op in display.ops() {
            match op {
                ExtendedPaintOp::BeginRoundedClip { radius, .. } => {
                    depth += 1;
                    radii.push(*radius);
                }
                ExtendedPaintOp::EndRoundedClip => depth -= 1,
                ExtendedPaintOp::Legacy(surface::PaintOp::Shape { color, corners, .. }) => {
                    observed.insert((color.0, color.1, color.2), (depth, *corners));
                }
                ExtendedPaintOp::Legacy(surface::PaintOp::Quad { color, radius, .. }) => {
                    observed.insert((color.0, color.1, color.2), (depth, Corners::all(*radius)));
                }
                ExtendedPaintOp::Legacy(surface::PaintOp::ShapeStroke { corners, .. }) => {
                    strokes.push((depth, *corners))
                }
                ExtendedPaintOp::Legacy(surface::PaintOp::Stroke { radius, .. }) => {
                    strokes.push((depth, Corners::all(*radius)))
                }
                _ => {}
            }
        }
        assert_eq!(depth, 0);
        assert_eq!(radii, vec![expected]);
        assert_eq!(observed[&(200, 0, 0)], (0, Corners::all(expected)));
        assert_eq!(observed[&(0, 200, 0)].0, 1);
        assert_eq!(observed[&(200, 200, 0)].0, 0);
        if focus == Some(owner) {
            assert!(
                strokes.contains(&(0, Corners::all(expected))),
                "{strokes:?}"
            );
        }
    };
    check(&dom, None, InteractionState::default(), 4.);
    check(&dom, Some(owner), InteractionState::default(), 8.);
    check(
        &dom,
        None,
        InteractionState {
            pressed: Some(owner),
            ..Default::default()
        },
        12.,
    );
    dom.set_presented_interaction_corners(owner, Corners::all(6.))
        .unwrap();
    check(&dom, Some(owner), InteractionState::default(), 6.);
    assert!(serde_json::to_value(dom.get(owner).unwrap())
        .unwrap()
        .get("rounded_presented_descendant_paint")
        .is_none());
}

#[test]
fn descendant_clip_and_face_use_the_same_visible_focus() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let fill = Color::rgb(10, 20, 30);
    let owner = dom
        .append(
            dom.root(),
            Node::new(Role::Button, "owner")
                .styled(box_style().radius(4.).background(fill))
                .keyboard_focus_only()
                .interaction_corners(None, None, Some(Corners::all(8.)))
                .clip_descendants_to_presented_corners(),
        )
        .unwrap();
    dom.append(
        owner,
        Node::new(Role::Text, "child")
            .text("Child")
            .styled(box_style()),
    )
    .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 200., 120., &mut Fonts)
        .unwrap();
    for (keyboard_focus_visible, expected) in [(true, 8.), (false, 4.)] {
        dom.set_keyboard_focus_visible(keyboard_focus_visible);
        let display = ExtendedDisplayList::compile_with_interaction(
            &dom,
            &layout,
            Some(owner),
            &BTreeMap::new(),
            InteractionState::default(),
        );
        let face_radius = display.ops().iter().find_map(|op| match op {
            ExtendedPaintOp::Legacy(surface::PaintOp::Quad { color, radius, .. })
                if *color == fill =>
            {
                Some(*radius)
            }
            _ => None,
        });
        let clip_radius = display.ops().iter().find_map(|op| match op {
            ExtendedPaintOp::BeginRoundedClip { radius, .. } => Some(*radius),
            _ => None,
        });
        assert_eq!(face_radius, Some(expected));
        assert_eq!(
            clip_radius, face_radius,
            "visible focus = {keyboard_focus_visible}"
        );
    }
}

#[test]
fn presented_descendant_clip_is_opt_in_and_legacy_paint_unchanged() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let owner = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "owner").styled(
                box_style()
                    .corners(Corners::start(12.))
                    .background(Color::rgb(10, 20, 30)),
            ),
        )
        .unwrap();
    dom.append(
        owner,
        Node::new(Role::Group, "child").styled(box_style().background(Color::rgb(40, 50, 60))),
    )
    .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 200., 120., &mut Fonts)
        .unwrap();
    let off = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &layout,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    assert!(markers(off.ops()).is_empty());
    let legacy = DisplayList::compile(&dom, &layout, None);
    let draws: Vec<_> = off
        .ops()
        .iter()
        .filter_map(|op| match op {
            ExtendedPaintOp::Legacy(draw) => Some(draw.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(legacy.ops, draws);
    let json = serde_json::to_value(dom.get(owner).unwrap()).unwrap();
    assert!(json.get("rounded_presented_descendant_paint").is_none());
}

#[test]
fn presented_descendant_clip_tracks_parent_interaction_with_asymmetric_corners() {
    let mut dom = MicroDom::new(Node::new(Role::Window, ""));
    let action = dom
        .append(
            dom.root(),
            Node::new(Role::Button, "action").styled(box_style()),
        )
        .unwrap();
    let face = dom
        .append(
            action,
            Node::new(Role::Group, "face")
                .styled(
                    box_style()
                        .corners(Corners::start(12.))
                        .background(Color::rgb(10, 20, 30)),
                )
                .interaction_corners(None, Some(Corners::end(8.)), Some(Corners::end(6.)))
                .interaction_corners_from_parent()
                .clip_descendants_to_presented_corners(),
        )
        .unwrap();
    dom.append(
        face,
        Node::new(Role::Text, "child")
            .text("Hello")
            .styled(box_style()),
    )
    .unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 200., 120., &mut Fonts)
        .unwrap();
    for (focus, interaction, expected) in [
        (None, InteractionState::default(), Corners::start(12.)),
        (Some(action), InteractionState::default(), Corners::end(6.)),
        (
            None,
            InteractionState {
                pressed: Some(action),
                ..Default::default()
            },
            Corners::end(8.),
        ),
    ] {
        let display = ExtendedDisplayList::compile_with_interaction(
            &dom,
            &layout,
            focus,
            &BTreeMap::new(),
            interaction,
        );
        let scopes: Vec<_> = display
            .ops()
            .iter()
            .filter_map(|op| match op {
                ExtendedPaintOp::BeginRoundedClip { rect, radius, .. } => Some((*rect, *radius)),
                _ => None,
            })
            .collect();
        let shape = display
            .ops()
            .iter()
            .find_map(|op| match op {
                ExtendedPaintOp::Legacy(surface::PaintOp::Shape { corners, color, .. })
                    if *color == Color::rgb(10, 20, 30) =>
                {
                    Some(*corners)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(shape, expected);
        assert_eq!(scopes.len(), 2);
        let b = layout.nodes[face.index()].bounds;
        let radius = expected.top_left.max(expected.top_right);
        assert!(scopes.iter().all(|(_, r)| *r == radius));
        if expected.top_left > 0. {
            assert!(scopes.iter().all(|(r, _)| r.x == b.x));
        } else {
            assert!(scopes.iter().all(|(r, _)| r.x == b.x - radius));
        }
    }
}
