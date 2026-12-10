//! `Node::aspect_ratio`: which size it gives, and what wins over it.
//! The viewport is 600 by 800 in every test.

use surface::*;

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (50., 20.)
    }
}

/// Lay out `nodes` as the children of a root with the `root` style and
/// return the size of the child at `target`.
fn size_in(root: Style, nodes: Vec<Node>, target: usize) -> (f32, f32) {
    let mut dom = MicroDom::new(Node::new(Role::Window, "root").styled(root));
    let ids: Vec<_> = nodes
        .into_iter()
        .map(|node| dom.append(dom.root(), node).unwrap())
        .collect();
    let layout = LayoutEngine::default()
        .compute(&dom, 600., 800., &mut Metrics)
        .unwrap();
    let bounds = layout.nodes[ids[target].index()].bounds;
    (bounds.width, bounds.height)
}
fn plain(style: Style) -> Node {
    Node::new(Role::Group, "item").styled(style)
}
fn item(style: Style, ratio: f32) -> Node {
    plain(style).aspect_ratio(ratio)
}
fn px(value: f32) -> Length {
    Length::Px(value)
}
fn column() -> Style {
    Style::column()
}
fn start_column() -> Style {
    Style::column().align(Align::Start)
}
fn start_row() -> Style {
    Style::row().align(Align::Start)
}
fn width(value: f32) -> Style {
    Style::default().width(px(value))
}
fn height(value: f32) -> Style {
    Style::default().height(px(value))
}

#[test]
fn a_set_width_gives_the_height_and_a_set_height_gives_the_width() {
    assert_eq!(
        size_in(column(), vec![item(width(200.), 2.)], 0),
        (200., 100.)
    );
    assert_eq!(
        size_in(start_row(), vec![item(width(200.), 2.)], 0),
        (200., 100.)
    );
    assert_eq!(
        size_in(start_row(), vec![item(height(100.), 2.)], 0),
        (200., 100.)
    );
    assert_eq!(
        size_in(start_column(), vec![item(height(100.), 2.)], 0),
        (200., 100.)
    );
    // A percentage of a known parent size counts as a set size.
    let half = Style::default().height(Length::Percent(0.5));
    assert_eq!(size_in(start_row(), vec![item(half, 2.)], 0), (800., 400.));
}

#[test]
fn a_node_with_both_sizes_or_with_neither_ignores_the_ratio() {
    let both = || width(200.).height(px(50.));
    let mut both_and_max = width(400.).height(px(100.));
    both_and_max.max_width = px(200.);
    assert_eq!(size_in(column(), vec![item(both(), 1.)], 0), (200., 50.));
    assert_eq!(
        size_in(column(), vec![item(both_and_max, 1.)], 0),
        (200., 100.)
    );
    // With no size in the style, the node is laid out as it is without a ratio.
    for root in [column(), start_column(), Style::row(), start_row()] {
        for style in [Style::default(), Style::default().grow(1.)] {
            assert_eq!(
                size_in(root.clone(), vec![item(style.clone(), 2.)], 0),
                size_in(root.clone(), vec![plain(style)], 0),
            );
        }
    }
    let text = || Node::new(Role::Text, "text").text("hello");
    assert_eq!(
        size_in(start_column(), vec![text().aspect_ratio(2.)], 0),
        (50., 20.)
    );
    // The root fills the viewport, so both of its sizes are set.
    let dom = MicroDom::new(Node::new(Role::Window, "root").aspect_ratio(1.));
    let layout = LayoutEngine::default()
        .compute(&dom, 600., 800., &mut Metrics)
        .unwrap();
    assert_eq!(layout.nodes[0].bounds, Rect::new(0., 0., 600., 800.));
}

#[test]
fn a_stretching_parent_wins_over_the_size_from_the_ratio() {
    // The cross size of a stretched child is the parent's, as in CSS.
    assert_eq!(
        size_in(column(), vec![item(height(100.), 2.)], 0),
        (600., 100.)
    );
    assert_eq!(
        size_in(Style::row(), vec![item(width(200.), 2.)], 0),
        (200., 800.)
    );
    // Any other alignment keeps the ratio.
    for align in [Align::Start, Align::Center, Align::End] {
        let row = Style::row().align(align);
        let column = Style::column().align(align);
        assert_eq!(size_in(row, vec![item(width(200.), 2.)], 0), (200., 100.));
        assert_eq!(
            size_in(column, vec![item(height(100.), 2.)], 0),
            (200., 100.)
        );
    }
}

#[test]
fn a_maximum_clamps_one_axis_and_the_other_axis_follows() {
    // On the axis that the style sets.
    let mut full_width = Style::default().width(Length::Percent(1.));
    full_width.max_width = px(320.);
    assert_eq!(
        size_in(column(), vec![item(full_width, 1.)], 0),
        (320., 320.)
    );
    // On the axis that the ratio gives.
    let mut low = width(400.);
    low.max_height = px(100.);
    assert_eq!(size_in(column(), vec![item(low, 1.)], 0), (100., 100.));
    let mut low_and_wide = Style::default().width(Length::Percent(1.));
    low_and_wide.max_height = px(100.);
    assert_eq!(
        size_in(column(), vec![item(low_and_wide, 2.)], 0),
        (200., 100.)
    );
    let mut narrow = height(400.);
    narrow.max_width = px(100.);
    assert_eq!(
        size_in(start_row(), vec![item(narrow, 1.)], 0),
        (100., 100.)
    );
}

#[test]
fn a_minimum_raises_its_own_axis_only() {
    let mut tall = width(100.);
    tall.min_height = 150.;
    assert_eq!(size_in(column(), vec![item(tall, 1.)], 0), (100., 150.));
    let mut wide = width(100.);
    wide.min_width = 300.;
    assert_eq!(size_in(column(), vec![item(wide, 1.)], 0), (300., 100.));
    let mut taller = height(100.);
    taller.min_height = 300.;
    assert_eq!(
        size_in(start_row(), vec![item(taller, 1.)], 0),
        (100., 300.)
    );
}

#[test]
fn grow_and_shrink_change_the_main_size_only() {
    // The ratio gives the starting width 200. Growth takes it to 600.
    let grown = height(100.).grow(1.);
    assert_eq!(size_in(start_row(), vec![item(grown, 2.)], 0), (600., 100.));
    // 100 is left in the row. The height stays at the width that the style set.
    let fixed = || plain(width(500.).height(px(10.)));
    let narrow = item(width(200.), 1.).shrink_to_fit_width();
    assert_eq!(size_in(start_row(), vec![fixed(), narrow], 1), (100., 200.));
    let fixed = plain(width(10.).height(px(700.)));
    let short = item(height(200.), 1.).shrink_to_fit_height();
    assert_eq!(size_in(start_column(), vec![fixed, short], 1), (200., 100.));
}

#[test]
fn content_and_position_do_not_change_the_size_from_the_ratio() {
    let absolute = width(100.).absolute(Insets::default());
    assert_eq!(size_in(column(), vec![item(absolute, 2.)], 0), (100., 50.));
    let text = Node::new(Role::Text, "text")
        .text("hello")
        .styled(width(200.))
        .aspect_ratio(2.);
    assert_eq!(size_in(column(), vec![text], 0), (200., 100.));
    // A child that is taller than the node overflows it.
    let mut dom = MicroDom::new(Node::new(Role::Window, "root"));
    let outer = dom.append(dom.root(), item(width(200.), 2.)).unwrap();
    let inner = dom.append(outer, plain(height(300.))).unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 600., 800., &mut Metrics)
        .unwrap();
    assert_eq!(
        layout.nodes[outer.index()].bounds,
        Rect::new(0., 0., 200., 100.)
    );
    assert_eq!(layout.nodes[inner.index()].bounds.height, 300.);
}

#[derive(Debug)]
struct Fixed;
impl MeasuredGroupLayout for Fixed {
    fn measure(&self, _: &[&Node], _: Option<f32>, _: &mut dyn TextMeasurer) -> (f32, f32) {
        (80., 48.)
    }
    fn place(&self, _: &[&Node], _: (f32, f32), _: &mut dyn TextMeasurer) -> Vec<Rect> {
        vec![Rect::new(4., 6., 40., 30.)]
    }
}

#[test]
fn a_measured_group_places_its_child_whatever_the_ratio() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "root").styled(start_row()));
    let group = dom
        .append(dom.root(), plain(Style::default()).measured_group(Fixed))
        .unwrap();
    let child = dom.append(group, item(width(200.), 2.)).unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 600., 800., &mut Metrics)
        .unwrap();
    assert_eq!(
        layout.nodes[group.index()].bounds,
        Rect::new(0., 0., 80., 48.)
    );
    assert_eq!(
        layout.nodes[child.index()].bounds,
        Rect::new(4., 6., 40., 30.)
    );
}

#[test]
fn a_ratio_that_is_not_positive_and_finite_is_a_layout_error() {
    for ratio in [0., -0., -1., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut dom = MicroDom::new(Node::new(Role::Window, "root"));
        dom.append(dom.root(), plain(width(10.))).unwrap();
        let bad = dom.append(dom.root(), item(width(200.), ratio)).unwrap();
        assert_eq!(bad.index(), 2);
        assert!(matches!(
            LayoutEngine::default().compute(&dom, 600., 800., &mut Metrics),
            Err(LayoutError::InvalidStyle(2))
        ));
    }
}

#[test]
fn a_changed_ratio_or_width_updates_a_layout_that_the_engine_keeps() {
    let scene = |ratio: Option<f32>| {
        let mut style = Style::default().width(Length::Percent(1.));
        style.max_width = px(320.);
        let node = plain(style).id("image");
        let node = match ratio {
            Some(ratio) => node.aspect_ratio(ratio),
            None => node,
        };
        let mut dom = MicroDom::new(Node::new(Role::Window, "root"));
        let id = dom.append(dom.root(), node).unwrap();
        (dom, id)
    };
    let mut engine = LayoutEngine::default();
    let mut size = |dom: &MicroDom, id: NodeId, viewport_width: f32| {
        let layout = engine
            .compute(dom, viewport_width, 800., &mut Metrics)
            .unwrap();
        let bounds = layout.nodes[id.index()].bounds;
        (bounds.width, bounds.height)
    };
    let (square, id) = scene(Some(1.));
    assert_eq!(size(&square, id, 200.), (200., 200.));
    assert_eq!(size(&square, id, 600.), (320., 320.));
    assert_eq!(size(&square, id, 200.), (200., 200.));
    let (wide, _) = scene(Some(2.));
    assert_eq!(size(&wide, id, 200.), (200., 100.));
    let (none, _) = scene(None);
    assert_eq!(size(&none, id, 200.), (200., 0.));
    assert_eq!(size(&square, id, 200.), (200., 200.));
}

#[test]
fn a_node_without_a_ratio_serializes_as_before_and_a_snapshot_keeps_a_ratio() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "root"));
    let without = dom.append(dom.root(), plain(width(200.)).id("a")).unwrap();
    assert_eq!(dom.get(without).unwrap().aspect_ratio_value(), None);
    let json = serde_json::to_string(&dom.snapshot()).unwrap();
    assert!(!json.contains("aspect_ratio"));
    // A snapshot from before the field existed has no such key and still loads.
    let restored = MicroDom::from_snapshot(serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(restored.get(without).unwrap().aspect_ratio_value(), None);

    let with = dom
        .append(dom.root(), item(width(200.), 2.).id("b"))
        .unwrap();
    let json = serde_json::to_string(&dom.snapshot()).unwrap();
    let restored = MicroDom::from_snapshot(serde_json::from_str(&json).unwrap()).unwrap();
    assert_eq!(restored.get(with).unwrap().aspect_ratio_value(), Some(2.));
    let mut engine = LayoutEngine::default();
    let a = engine.compute(&dom, 600., 800., &mut Metrics).unwrap();
    let b = engine.compute(&restored, 600., 800., &mut Metrics).unwrap();
    assert_eq!(a.nodes, b.nodes);
    assert_eq!(a.nodes[with.index()].bounds, Rect::new(0., 0., 200., 100.));
}

/// Lay out `node` as the only child of a 300 by 200 box at the top left of
/// the viewport, and return its bounds.
fn positioned(node: Node) -> Rect {
    let mut dom = MicroDom::new(Node::new(Role::Window, "root").styled(start_column()));
    let parent = dom
        .append(dom.root(), plain(width(300.).height(px(200.))))
        .unwrap();
    let id = dom.append(parent, node).unwrap();
    let layout = LayoutEngine::default()
        .compute(&dom, 600., 800., &mut Metrics)
        .unwrap();
    layout.nodes[id.index()].bounds
}
fn insets(left: Option<f32>, top: Option<f32>, right: Option<f32>, bottom: Option<f32>) -> Insets {
    let length = |value: Option<f32>| value.map_or(Length::Auto, Length::Px);
    Insets {
        left: length(left),
        top: length(top),
        right: length(right),
        bottom: length(bottom),
    }
}

#[test]
fn opposite_insets_of_an_absolute_or_fixed_node_count_as_a_set_size() {
    let sides = insets(Some(10.), None, Some(20.), None);
    let ends = insets(None, Some(0.), None, Some(0.));
    let all = Insets::all(10.);
    let absolute = |inset: Insets| Style::default().absolute(inset);
    let fixed = |inset: Insets| Style::default().fixed(inset);
    // Left and right give the width, and the ratio gives the height.
    assert_eq!(
        positioned(item(absolute(sides), 2.)),
        Rect::new(10., 0., 270., 135.)
    );
    assert_eq!(
        positioned(plain(absolute(sides))),
        Rect::new(10., 0., 270., 0.)
    );
    // Top and bottom alone give the height, and the ratio gives the width.
    assert_eq!(
        positioned(item(absolute(ends), 2.)),
        Rect::new(0., 0., 400., 200.)
    );
    assert_eq!(
        positioned(plain(absolute(ends))),
        Rect::new(0., 0., 0., 200.)
    );
    // With all four, the width wins. The bottom inset is not used.
    assert_eq!(
        positioned(item(absolute(all), 2.)),
        Rect::new(10., 10., 280., 140.)
    );
    assert_eq!(
        positioned(plain(absolute(all))),
        Rect::new(10., 10., 280., 180.)
    );
    // A size that the style sets wins over the insets of the other axis.
    // The ratio gives the other size, and the far inset is not used.
    assert_eq!(
        positioned(item(absolute(sides).height(px(50.)), 2.)),
        Rect::new(10., 0., 100., 50.)
    );
    assert_eq!(
        positioned(item(absolute(ends).width(px(100.)), 2.)),
        Rect::new(0., 0., 100., 50.)
    );
    assert_eq!(
        positioned(item(absolute(all).width(px(100.)), 2.)),
        Rect::new(10., 10., 100., 50.)
    );
    // A fixed node measures its insets from the viewport.
    assert_eq!(
        positioned(item(fixed(sides), 2.)),
        Rect::new(10., 0., 570., 285.)
    );
    assert_eq!(
        positioned(item(fixed(ends), 2.)),
        Rect::new(0., 0., 1600., 800.)
    );
    assert_eq!(
        positioned(item(fixed(all), 2.)),
        Rect::new(10., 10., 580., 290.)
    );
}

#[test]
fn an_absolute_or_fixed_leaf_without_a_size_can_get_its_height_from_its_measured_width() {
    let text = |style: Style| Node::new(Role::Text, "text").text("hello").styled(style);
    let styles = || {
        [
            Style::default().absolute(Insets::default()),
            Style::default().fixed(Insets::default()),
        ]
    };
    for style in styles() {
        // The measured text is 50 by 20. The height is the larger of the
        // measured height and the width divided by the ratio.
        assert_eq!(positioned(text(style.clone())), Rect::new(0., 0., 50., 20.));
        assert_eq!(
            positioned(text(style.clone()).aspect_ratio(2.)),
            Rect::new(0., 0., 50., 25.)
        );
        assert_eq!(
            positioned(text(style.clone()).aspect_ratio(0.5)),
            Rect::new(0., 0., 50., 100.)
        );
        assert_eq!(
            positioned(text(style.clone()).aspect_ratio(5.)),
            Rect::new(0., 0., 50., 20.)
        );
        // A measured group is 80 by 48.
        let group = |ratio: f32| {
            let mut dom = MicroDom::new(Node::new(Role::Window, "root"));
            let node = plain(style.clone()).measured_group(Fixed);
            let group = dom.append(dom.root(), node.aspect_ratio(ratio)).unwrap();
            dom.append(group, plain(Style::default())).unwrap();
            let layout = LayoutEngine::default()
                .compute(&dom, 600., 800., &mut Metrics)
                .unwrap();
            layout.nodes[group.index()].bounds
        };
        assert_eq!(group(1.), Rect::new(0., 0., 80., 80.));
        assert_eq!(group(4.), Rect::new(0., 0., 80., 48.));
        // A node with no content has no width to start from.
        assert_eq!(positioned(item(style, 2.)), Rect::new(0., 0., 0., 0.));
    }
    // A node with children keeps the size of its content.
    for style in styles() {
        let mut dom = MicroDom::new(Node::new(Role::Window, "root").styled(start_column()));
        let outer = dom.append(dom.root(), item(style, 2.)).unwrap();
        dom.append(outer, plain(width(100.).height(px(30.))))
            .unwrap();
        let layout = LayoutEngine::default()
            .compute(&dom, 600., 800., &mut Metrics)
            .unwrap();
        assert_eq!(
            layout.nodes[outer.index()].bounds,
            Rect::new(0., 0., 100., 30.)
        );
    }
}

#[test]
fn a_node_in_the_flow_without_a_set_size_adds_nothing_to_a_container_that_fits_its_content() {
    // Each container takes its size from its content on one axis or on both.
    let containers = [
        column(),
        start_column(),
        Style::row(),
        start_row(),
        column().width(px(300.)),
        start_column().width(px(300.)).gap(8.),
        Style::row().height(px(100.)),
        start_row().height(px(100.)).gap(8.),
    ];
    let roots = [column(), start_column(), Style::row(), start_row()];
    let leaves: [fn() -> Node; 2] = [
        || Node::new(Role::Group, "item"),
        || Node::new(Role::Text, "text").text("hello"),
    ];
    let flags = [(false, false), (true, false), (false, true), (true, true)];
    let mut cases = 0;
    for root in &roots {
        for container in &containers {
            for leaf in leaves {
                for grow in [0., 1.] {
                    for (shrink_width, shrink_height) in flags {
                        let scene = |ratio: Option<f32>| {
                            let mut node = leaf().styled(Style::default().grow(grow));
                            if shrink_width {
                                node = node.shrink_to_fit_width();
                            }
                            if shrink_height {
                                node = node.shrink_to_fit_height();
                            }
                            if let Some(ratio) = ratio {
                                node = node.aspect_ratio(ratio);
                            }
                            let mut dom =
                                MicroDom::new(Node::new(Role::Window, "root").styled(root.clone()));
                            let outer = dom.append(dom.root(), plain(container.clone())).unwrap();
                            dom.append(outer, plain(width(40.).height(px(30.))))
                                .unwrap();
                            dom.append(outer, node).unwrap();
                            LayoutEngine::default()
                                .compute(&dom, 600., 800., &mut Metrics)
                                .unwrap()
                                .nodes
                        };
                        for ratio in [0.5, 2.] {
                            assert_eq!(
                                scene(Some(ratio)),
                                scene(None),
                                "root {root:?}, container {container:?}, grow {grow}, \
                                 shrink {shrink_width} {shrink_height}, ratio {ratio}"
                            );
                        }
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 512);
}

#[test]
fn a_ratio_holds_inside_a_scroll_container() {
    let scene = |scroll_y: f32| {
        let mut scroller = column().clip(true).width(px(300.)).height(px(100.));
        scroller.scroll_y = scroll_y;
        let mut dom = MicroDom::new(Node::new(Role::Window, "root").styled(start_column()));
        let outer = dom.append(dom.root(), plain(scroller)).unwrap();
        let square = dom.append(outer, item(width(200.), 1.)).unwrap();
        let wide = dom
            .append(outer, item(Style::default().width(Length::Percent(1.)), 2.))
            .unwrap();
        let layout = LayoutEngine::default()
            .compute(&dom, 600., 800., &mut Metrics)
            .unwrap();
        (
            layout.nodes[outer.index()].bounds,
            layout.nodes[square.index()].bounds,
            layout.nodes[wide.index()].bounds,
            scroll_extent(&dom, &layout, outer),
        )
    };
    // The children are taller than the container. They keep their ratio
    // and overflow, and the scroll extent counts them.
    assert_eq!(
        scene(0.),
        (
            Rect::new(0., 0., 300., 100.),
            Rect::new(0., 0., 200., 200.),
            Rect::new(0., 200., 300., 150.),
            Some((300., 350.)),
        )
    );
    // The scroll offset moves them. It does not change a size.
    assert_eq!(
        scene(120.),
        (
            Rect::new(0., 0., 300., 100.),
            Rect::new(0., -120., 200., 200.),
            Rect::new(0., 80., 300., 150.),
            Some((300., 350.)),
        )
    );
}
