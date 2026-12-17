use std::collections::BTreeMap;

use surface::testing::FixedMetrics;
use surface::{
    drag_offset, page_offset, scrollbar_layout, Callback, Cell, CellFlags, CellGrid, CellGridPaint,
    Color, Corners, DisplayList, Easing, EdgeFade, Element, ExtendedDisplayList, FontFamily,
    InteractionState, LayoutEngine, Length, MicroDom, Node, Props, RasterImage, Rect, Role,
    ScrollbarMetrics, Style, TextAlignment, TextDecoration, TextMeasurer, TextSelectionColors,
    Transform2D, Transition,
};

#[test]
fn cell_grid_flags_accessors_debug_and_paint_validation() {
    let mut flags = CellFlags::BOLD | CellFlags::UNDERLINE;
    flags |= CellFlags::STRIKETHROUGH;
    assert!(flags.contains(CellFlags::BOLD));
    assert!(flags.contains(CellFlags::UNDERLINE));
    assert!(flags.contains(CellFlags::STRIKETHROUGH));
    assert_ne!(flags.bits(), 0);

    let default_cell = Cell::default();
    assert_eq!(default_cell, Cell::EMPTY);
    let fg = Color::rgb(10, 20, 30);
    let bg = Color::rgb(40, 50, 60);
    let normal = Cell::new('A', fg, bg);
    assert_eq!(normal.drawn_colors(), (fg, bg));

    let grid = CellGrid::new(2, 1, vec![normal, Cell::EMPTY])
        .expect("valid grid")
        .font_family(FontFamily::Named("Mono".into()))
        .font_size(14.0)
        .font_size(-1.0) // ignored
        .line_height(20.0)
        .line_height(f32::NAN); // ignored
    assert_eq!(grid.cells().len(), 2);
    assert_eq!(grid.family(), &FontFamily::Named("Mono".into()));
    assert_eq!(grid.size(), 14.0);
    assert_eq!(grid.row_height(), 20.0);
    assert!(format!("{grid:?}").contains("CellGrid"));

    // Invalid rect / clip rejected by CellGridPaint
    let good = Rect::new(0., 0., 50., 50.);
    let bad = Rect::new(f32::NAN, 0., 50., 50.);
    assert!(CellGridPaint::new(grid.clone(), bad, good).is_none());
    let paint = CellGridPaint::new(grid, good, Rect::new(10., 10., 20., 20.)).expect("visible");
    assert_eq!(paint.clip(), Rect::new(10., 10., 20., 20.));
}

#[test]
fn easing_bisection_fallback_and_transform_and_raster_accessors() {
    // CubicBezier with zero initial slope forces Newton break -> bisection solver
    let steep = Easing::CubicBezier(1.0, 0.0, 0.0, 1.0);
    assert!(steep.is_valid());
    let mid = steep.sample(0.5);
    assert!(mid.is_finite() && (0.0..=1.0).contains(&mid));
    let near_zero = steep.sample(0.001);
    assert!(near_zero.is_finite());
    let near_one = steep.sample(0.999);
    assert!(near_one.is_finite());

    let flat = Easing::CubicBezier(0.0, 0.0, 1.0, 1.0);
    assert!(flat.sample(0.3).is_finite());
    assert_eq!(Easing::CubicBezier(f32::NAN, 0., 0., 1.).sample(0.4), 0.4);
    assert_eq!(Easing::Linear.sample(f32::NAN), 0.0);
    assert!(Transition::new(100.0, steep).is_valid());

    let t = Transform2D::default();
    assert_eq!(t.translate_x, 0.0);
    assert_eq!(t.scale_x, 1.0);
    assert_eq!(t.scale_y, 1.0);

    let img = RasterImage::new(3, 2, vec![255u8; 3 * 2 * 4]).expect("valid image");
    assert_eq!(img.width(), 3);
    assert_eq!(img.height(), 2);
    assert!(format!("{img:?}").contains("RasterImage"));

    // EdgeFade helpers
    let fade = EdgeFade::all(8.);
    assert!(fade.is_active());
    assert!(!EdgeFade::ZERO.is_active());

    // Element + Callback + Props helpers
    let cb = Callback::new(|_: ()| {});
    assert_eq!(format!("{cb:?}"), "<callback>");
    let tree = Element::Fragment(vec![
        Element::from_number(42),
        Element::Empty,
        Element::intrinsic(
            "button",
            Props::default().with_id("go").with_on_click(cb),
            vec![Element::text("Go")],
        ),
    ]);
    assert!(tree.find_on_click("go").is_some());
    assert!(tree.find_on_click("nope").is_none());
    assert_eq!(tree.text_content(), "42Go");
    let snap = tree.surface_snapshot();
    assert!(!snap.nodes.is_empty());
    assert!(snap.get("root/fragment/1").is_none());
    assert!(snap.get("go").is_none());
    assert_eq!(snap.get("root/fragment/2"), snap.find_by_semantic_id("go"));
    assert_eq!(
        snap.get("root/fragment/2/0").unwrap().text.as_deref(),
        Some("Go")
    );
}

#[test]
fn display_list_legacy_and_opacity_groups_cover_paint_and_testing_measurer() {
    let mut fm = FixedMetrics;
    let cell = fm.cell_metrics(&surface::TextStyle::new(14.0));
    assert!(cell.width > 0. && cell.height > 0.);
    let (w, h) = fm.measure("hello", 14.0, Some(100.0));
    assert!(w > 0. && h > 0.);

    let mut dom = MicroDom::new(Node::new(Role::Main, "Root").id("root").styled(Style {
        width: Length::Px(300.),
        height: Length::Px(200.),
        ..Default::default()
    }));
    let root = dom.root();
    let img = RasterImage::new(2, 2, vec![200u8; 16]).unwrap();
    let child_img = dom
        .append(
            root,
            Node::new(Role::Group, "Pic")
                .id("pic")
                .raster_image(img)
                .styled(Style {
                    width: Length::Px(40.),
                    height: Length::Px(40.),
                    corners: Some(Corners::all(4.)),
                    ..Default::default()
                }),
        )
        .unwrap();
    let child_input = dom
        .append(
            root,
            Node::new(Role::TextInput, "Input")
                .id("inp")
                .text("selected text")
                .styled(Style {
                    width: Length::Px(200.),
                    height: Length::Px(32.),
                    ..Default::default()
                }),
        )
        .unwrap();
    dom.set_presented_text_input_alignment(child_input, Some(TextAlignment::Center))
        .unwrap();

    let layout = LayoutEngine::default()
        .compute(&dom, 300., 200., &mut fm)
        .unwrap();

    let mut decorations = BTreeMap::new();
    decorations.insert(
        child_input,
        TextDecoration {
            selection: vec![Rect::new(0., 0., 50., 16.)],
            caret: Some(Rect::new(50., 0., 2., 16.)),
            ..Default::default()
        },
    );

    // Legacy DisplayList::compile hits legacy CompileOp defaults (raster, text_selection, aligned)
    let legacy = DisplayList::compile_with_text(&dom, &layout, Some(child_input), &decorations);
    assert!(!legacy.ops.is_empty());

    // ExtendedDisplayList::compile_with_opacity_groups covers opacity group wrapper
    let sel_colors = TextSelectionColors {
        background: Color::rgb(0, 100, 200),
        foreground: Color::rgb(255, 255, 255),
    };
    let ext = ExtendedDisplayList::compile_with_opacity_groups(
        &dom,
        &layout,
        Some(child_input),
        &decorations,
        InteractionState::default(),
        Some(sel_colors),
        &[(0..layout.paint_order.len(), 0.5)],
    );
    assert!(!ext.ops().is_empty());
    let _ = child_img;
}

#[test]
fn scrollbar_math_and_microdom_presentation_helpers() {
    let mut fm = FixedMetrics;
    let mut dom = MicroDom::new(Node::new(Role::Main, "Root").id("root").styled(Style {
        width: Length::Px(120.),
        height: Length::Px(100.),
        clip: true,
        ..Default::default()
    }));
    let root = dom.root();
    let big = dom
        .append(
            root,
            Node::new(Role::Group, "Big")
                .id("big")
                .edge_fade(EdgeFade::horizontal(4., 4.))
                .disclosure_expanded(true)
                .menu_expanded(true)
                .current_page(true)
                .styled(Style {
                    width: Length::Px(300.),
                    height: Length::Px(300.),
                    ..Default::default()
                }),
        )
        .unwrap();
    assert_eq!(
        dom.get(big).unwrap().edge_fade_value(),
        Some(EdgeFade::horizontal(4., 4.))
    );
    dom.set_presented_text_input_placeholder_ink(
        big,
        std::sync::Arc::new(("hint".to_owned(), Color::rgb(10, 20, 30))),
        Color::rgb(10, 20, 30),
    )
    .unwrap();
    dom.clear_presented_text_input_placeholder(big).unwrap();

    let layout = LayoutEngine::default()
        .compute(&dom, 120., 100., &mut fm)
        .unwrap();
    let metrics = ScrollbarMetrics::default();
    let bars = scrollbar_layout(&dom, &layout, root, metrics).expect("both bars overflow");
    let vbar = bars.vertical.expect("vertical bar");
    let hbar = bars.horizontal.expect("horizontal bar");

    assert!(page_offset(vbar, true, metrics) > 0.0);
    assert_eq!(page_offset(vbar, false, metrics), 0.0);
    assert!(page_offset(hbar, true, metrics) > 0.0);

    // drag_offset edge cases: zero travel (thumb >= track), non-finite pointer, normal drag
    assert_eq!(drag_offset(10., 0., 50., 20., 20., 100.), 10.);
    assert_eq!(drag_offset(10., 0., f32::NAN, 100., 20., 100.), 10.);
    assert!(drag_offset(0., 0., 40., 100., 20., 100.) > 0.0);
}
