use std::collections::BTreeMap;

use surface::{
    Cell, CellFlags, CellGrid, Color, EdgeFade, ExtendedDisplayList, ExtendedPaintOp, FillContour,
    InteractionState, LayoutEngine, Length, MicroDom, Node, RasterImage, Rect, Role, Style,
    TextMeasurer,
};

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.6, size)
    }
}

fn build_scene(clip: bool, fade: Option<EdgeFade>, rounded: Option<f32>) -> MicroDom {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let mut container = Node::new(Role::Group, "Strip").id("strip").styled(
        Style::row()
            .width(Length::Px(200.))
            .height(Length::Px(48.))
            .background(Color::rgb(240, 240, 245))
            .clip(clip),
    );
    if let Some(fade) = fade {
        container = container.edge_fade(fade);
    }
    if let Some(radius) = rounded {
        container = container.clip_rounded_paint(radius);
    }
    let strip = dom.append(dom.root(), container).unwrap();

    // Text child
    dom.append(
        strip,
        Node::new(Role::Text, "")
            .id("label")
            .text("Tab Alpha")
            .styled(
                Style::default()
                    .width(Length::Px(60.))
                    .height(Length::Px(24.)),
            ),
    )
    .unwrap();

    // Icon (FillContour) child
    let icon = FillContour::new([[2., 2.], [18., 2.], [10., 18.]], Color::rgb(20, 40, 80)).unwrap();
    dom.append(
        strip,
        Node::new(Role::Group, "")
            .id("icon")
            .fill_contour(icon)
            .styled(
                Style::default()
                    .width(Length::Px(20.))
                    .height(Length::Px(20.)),
            ),
    )
    .unwrap();

    // Raster image child
    let image = RasterImage::new(2, 2, vec![180, 50, 40, 255].repeat(4)).unwrap();
    dom.append(
        strip,
        Node::new(Role::Group, "Thumb")
            .id("thumb")
            .raster_image(image)
            .styled(
                Style::default()
                    .width(Length::Px(24.))
                    .height(Length::Px(24.)),
            ),
    )
    .unwrap();

    // CellGrid child
    let cell = Cell {
        character: 'A',
        foreground: Color::rgb(255, 255, 255),
        background: Color::rgb(12, 34, 56),
        flags: CellFlags::default(),
    };
    let grid = CellGrid::new(4, 1, vec![cell; 4]).unwrap();
    dom.append(
        strip,
        Node::new(Role::Group, "Grid")
            .id("grid")
            .cell_grid(grid)
            .styled(
                Style::default()
                    .width(Length::Px(40.))
                    .height(Length::Px(24.)),
            ),
    )
    .unwrap();

    dom
}

#[test]
fn nodes_without_edge_fade_or_zero_or_unclipped_produce_identical_display_list_and_layout() {
    let mut layout_engine = LayoutEngine::default();
    let baseline_dom = build_scene(true, None, None);
    let baseline_layout = layout_engine
        .compute(&baseline_dom, 240., 80., &mut Metrics)
        .unwrap();
    let baseline_list = ExtendedDisplayList::compile_with_interaction(
        &baseline_dom,
        &baseline_layout,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    assert!(!baseline_list.ops().iter().any(|op| matches!(
        op,
        ExtendedPaintOp::BeginEdgeFade { .. } | ExtendedPaintOp::EndEdgeFade
    )));

    // EdgeFade::ZERO and invalid fades emit the exact same display list.
    for fade in [
        EdgeFade::ZERO,
        EdgeFade::new(-4., 0., 0., 0.),
        EdgeFade::new(f32::NAN, 12., 0., 0.),
        EdgeFade::new(f32::INFINITY, 0., 0., 0.),
    ] {
        let dom = build_scene(true, Some(fade), None);
        let computed = layout_engine
            .compute(&dom, 240., 80., &mut Metrics)
            .unwrap();
        let list = ExtendedDisplayList::compile_with_interaction(
            &dom,
            &computed,
            None,
            &BTreeMap::new(),
            InteractionState::default(),
        );
        assert_eq!(computed.nodes, baseline_layout.nodes);
        assert_eq!(list.ops(), baseline_list.ops(), "fade={fade:?}");
    }

    // Unclipped node with EdgeFade emits no BeginEdgeFade scope.
    let unclipped = build_scene(false, Some(EdgeFade::horizontal(24., 24.)), None);
    let computed = layout_engine
        .compute(&unclipped, 240., 80., &mut Metrics)
        .unwrap();
    let list = ExtendedDisplayList::compile_with_interaction(
        &unclipped,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    assert!(!list
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::BeginEdgeFade { .. })));
}

#[test]
fn edge_fade_wraps_all_descendant_lanes_without_changing_layout_or_fading_container_bg() {
    let mut layout_engine = LayoutEngine::default();
    let plain_dom = build_scene(true, None, None);
    let plain_layout = layout_engine
        .compute(&plain_dom, 240., 80., &mut Metrics)
        .unwrap();

    for fade in [
        EdgeFade::horizontal(24., 24.),
        EdgeFade::horizontal(0., 24.),
        EdgeFade::horizontal(24., 0.),
        EdgeFade::vertical(16., 0.),
        EdgeFade::vertical(0., 20.),
        EdgeFade::new(12., 24., 8., 16.),
    ] {
        let dom = build_scene(true, Some(fade), None);
        let computed = layout_engine
            .compute(&dom, 240., 80., &mut Metrics)
            .unwrap();
        // Layout bounds and clips stay identical.
        assert_eq!(computed.nodes, plain_layout.nodes, "fade={fade:?}");

        let list = ExtendedDisplayList::compile_with_interaction(
            &dom,
            &computed,
            None,
            &BTreeMap::new(),
            InteractionState::default(),
        );
        let ops = list.ops();
        let begin_idx = ops
            .iter()
            .position(|op| {
                matches!(
                    op,
                    ExtendedPaintOp::BeginEdgeFade {
                        rect,
                        clip,
                        fade: actual
                    } if *rect == Rect::new(0., 0., 200., 48.)
                        && *clip == Rect::new(0., 0., 200., 48.)
                        && *actual == fade
                )
            })
            .expect("BeginEdgeFade emitted");
        let end_idx = ops
            .iter()
            .position(|op| matches!(op, ExtendedPaintOp::EndEdgeFade))
            .expect("EndEdgeFade emitted");
        assert!(
            begin_idx > 0,
            "container background stays outside edge fade"
        );
        assert!(end_idx > begin_idx);

        let inside = &ops[begin_idx + 1..end_idx];
        assert!(inside.iter().any(|op| matches!(
            op,
            ExtendedPaintOp::Legacy(surface::PaintOp::Text { .. })
                | ExtendedPaintOp::Legacy(surface::PaintOp::StyledText { .. })
        )));
        assert!(inside
            .iter()
            .any(|op| matches!(op, ExtendedPaintOp::FillPath(_))));
        assert!(inside
            .iter()
            .any(|op| matches!(op, ExtendedPaintOp::Raster(_))));
        assert!(inside
            .iter()
            .any(|op| matches!(op, ExtendedPaintOp::CellGrid(_))));
    }
}

#[test]
fn edge_fade_nests_cleanly_with_rounded_clips() {
    let mut layout_engine = LayoutEngine::default();
    let dom = build_scene(true, Some(EdgeFade::horizontal(20., 20.)), Some(12.));
    let computed = layout_engine
        .compute(&dom, 240., 80., &mut Metrics)
        .unwrap();
    let list = ExtendedDisplayList::compile_with_interaction(
        &dom,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    // Verify balanced nesting of BeginRoundedClip/EndRoundedClip and BeginEdgeFade/EndEdgeFade.
    let mut stack = Vec::new();
    let mut saw_rounded = false;
    let mut saw_fade = false;
    for op in list.ops() {
        match op {
            ExtendedPaintOp::BeginRoundedClip { .. } => {
                saw_rounded = true;
                stack.push("rounded");
            }
            ExtendedPaintOp::EndRoundedClip => {
                assert_eq!(stack.pop(), Some("rounded"));
            }
            ExtendedPaintOp::BeginEdgeFade { .. } => {
                saw_fade = true;
                stack.push("fade");
            }
            ExtendedPaintOp::EndEdgeFade => {
                assert_eq!(stack.pop(), Some("fade"));
            }
            _ => {}
        }
    }
    assert!(saw_rounded && saw_fade);
    assert!(stack.is_empty());
}
