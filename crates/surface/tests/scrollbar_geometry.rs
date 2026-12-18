use surface::{
    drag_offset, page_offset, scrollbar_layout, Bar, Insets, LayoutEngine, Length, MicroDom, Node,
    Rect, Role, ScrollbarMetrics, Style, TextMeasurer,
};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size)
    }
}

fn scroller_dom(
    view_w: f32,
    view_h: f32,
    content_w: f32,
    content_h: f32,
    scroll_x: f32,
    scroll_y: f32,
) -> (MicroDom, surface::NodeId) {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let mut s = Style::column()
        .width(Length::Px(view_w))
        .height(Length::Px(view_h))
        .clip(true);
    s.scroll_x = scroll_x;
    s.scroll_y = scroll_y;
    let scroller = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Scroller").id("s").styled(s),
        )
        .unwrap();
    dom.append(
        scroller,
        Node::new(Role::Group, "Content").styled(
            Style::default()
                .width(Length::Px(content_w))
                .height(Length::Px(content_h)),
        ),
    )
    .unwrap();
    (dom, scroller)
}

fn compute(dom: &MicroDom) -> surface::ComputedDom {
    let mut engine = LayoutEngine::default();
    engine.compute(dom, 400., 400., &mut FixedMetrics).unwrap()
}

#[test]
fn vertical_thumb_size_and_position() {
    let metrics = ScrollbarMetrics::default();
    for (offset, expected_y) in [(0., 0.), (400., 80.), (800., 160.)] {
        let (dom, scroller) = scroller_dom(100., 200., 100., 1000., 0., offset);
        let computed = compute(&dom);
        let layout = scrollbar_layout(&dom, &computed, scroller, metrics).expect("vertical bar");
        assert!(layout.horizontal.is_none());
        let v = layout.vertical.expect("vertical bar present");
        assert_eq!(v.track, Rect::new(90., 0., 10., 200.));
        assert_eq!(v.thumb, Rect::new(90., expected_y, 10., 40.));
        assert_eq!(v.max_offset, 800.);
        assert_eq!(v.offset, offset);
    }
}

#[test]
fn min_thumb_enforced_and_mapped_across_full_range() {
    let metrics = ScrollbarMetrics::default();
    for (offset, expected_y) in [(0., 0.), (49_900., 88.), (99_800., 176.)] {
        let (dom, scroller) = scroller_dom(100., 200., 100., 100_000., 0., offset);
        let computed = compute(&dom);
        let v = scrollbar_layout(&dom, &computed, scroller, metrics)
            .expect("vertical bar")
            .vertical
            .expect("vertical");
        assert_eq!(v.thumb.height, 24.);
        assert_eq!(v.thumb.y, expected_y);
        assert_eq!(v.max_offset, 99_800.);
    }
}

#[test]
fn fit_and_sub_half_pixel_overflow_produce_no_bar() {
    let metrics = ScrollbarMetrics::default();
    for content_h in [200., 200.3] {
        let (dom, scroller) = scroller_dom(100., 200., 100., content_h, 0., 0.);
        let computed = compute(&dom);
        assert_eq!(
            scrollbar_layout(&dom, &computed, scroller, metrics),
            None,
            "content height {content_h} must not produce a scrollbar"
        );
    }

    // Direct ComputedDom check (bypassing Taffy's whole-pixel rounding) pins the 0.5 px threshold.
    let (dom, scroller) = scroller_dom(100., 200., 100., 200., 0., 0.);
    let mut computed = compute(&dom);
    let child_idx = dom.children(scroller).next().unwrap().index();
    computed.nodes[child_idx].bounds.height = 200.5;
    assert_eq!(scrollbar_layout(&dom, &computed, scroller, metrics), None);
    computed.nodes[child_idx].bounds.height = 200.6;
    assert!(scrollbar_layout(&dom, &computed, scroller, metrics).is_some());
}

#[test]
fn both_bars_shorten_tracks_by_thickness() {
    let metrics = ScrollbarMetrics::default();
    let (dom, scroller) = scroller_dom(100., 200., 300., 1000., 0., 0.);
    let computed = compute(&dom);
    let layout = scrollbar_layout(&dom, &computed, scroller, metrics).expect("both bars");
    let v = layout.vertical.expect("vertical bar");
    let h = layout.horizontal.expect("horizontal bar");

    assert_eq!(v.track, Rect::new(90., 0., 10., 190.));
    assert_eq!(v.thumb, Rect::new(90., 0., 10., 38.));
    assert_eq!(v.max_offset, 800.);

    assert_eq!(h.track, Rect::new(0., 190., 90., 10.));
    assert_eq!(h.thumb, Rect::new(0., 190., 30., 10.));
    assert_eq!(h.max_offset, 200.);
}

#[test]
fn tiny_scroller_caps_min_thumb_to_track() {
    let metrics = ScrollbarMetrics::default();
    let (dom, scroller) = scroller_dom(100., 20., 100., 1000., 0., 500.);
    let computed = compute(&dom);
    let v = scrollbar_layout(&dom, &computed, scroller, metrics)
        .expect("vertical bar")
        .vertical
        .expect("vertical");
    assert_eq!(v.track, Rect::new(90., 0., 10., 20.));
    assert_eq!(v.thumb, Rect::new(90., 0., 10., 20.));
}

#[test]
fn fixed_child_ignored_and_anonymous_clip_child_counted() {
    let metrics = ScrollbarMetrics::default();

    // Fixed child far below does not enlarge extent.
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let scroller = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Scroller").id("s").styled(
                Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(200.))
                    .clip(true),
            ),
        )
        .unwrap();
    dom.append(
        scroller,
        Node::new(Role::Group, "Short").styled(
            Style::default()
                .width(Length::Px(100.))
                .height(Length::Px(150.)),
        ),
    )
    .unwrap();
    dom.append(
        scroller,
        Node::new(Role::Group, "FixedOverlay").styled(
            Style::default()
                .fixed(Insets {
                    left: Length::Px(0.),
                    top: Length::Px(1000.),
                    right: Length::Auto,
                    bottom: Length::Auto,
                })
                .width(Length::Px(50.))
                .height(Length::Px(50.)),
        ),
    )
    .unwrap();
    let computed = compute(&dom);
    assert_eq!(scrollbar_layout(&dom, &computed, scroller, metrics), None);

    // Anonymous clipped child inside scroller still counts as content.
    let mut dom2 = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let scroller2 = dom2
        .append(
            dom2.root(),
            Node::new(Role::Group, "Scroller").id("s").styled(
                Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(200.))
                    .clip(true),
            ),
        )
        .unwrap();
    dom2.append(
        scroller2,
        Node::new(Role::Group, "AnonClip").styled(
            Style::default()
                .width(Length::Px(100.))
                .height(Length::Px(600.))
                .clip(true),
        ),
    )
    .unwrap();
    let computed2 = compute(&dom2);
    let v = scrollbar_layout(&dom2, &computed2, scroller2, metrics)
        .expect("bar for anonymous clipped child")
        .vertical
        .expect("vertical");
    assert_eq!(v.max_offset, 400.);
}

#[test]
fn drag_offset_and_page_offset_clamp_and_handle_zero_travel() {
    let metrics = ScrollbarMetrics::default();
    let bar = Bar {
        track: Rect::new(90., 0., 10., 200.),
        thumb: Rect::new(90., 0., 10., 40.),
        max_offset: 800.,
        offset: 50.,
        viewport: 200.,
    };
    // Page down: 50 + 0.9 * 200 = 230.
    assert_eq!(page_offset(bar, true, metrics), 230.);
    // Page up clamps at 0.
    assert_eq!(page_offset(bar, false, metrics), 0.);
    // Page down near end clamps at max_offset.
    let near_end = Bar {
        offset: 750.,
        ..bar
    };
    assert_eq!(page_offset(near_end, true, metrics), 800.);

    // Drag across travel range (200 - 40 = 160 -> 5px offset per 1px pointer).
    assert_eq!(drag_offset(0., 20., 60., 200., 40., 800.), 200.);
    assert_eq!(drag_offset(0., 20., 500., 200., 40., 800.), 800.);
    assert_eq!(drag_offset(200., 60., -100., 200., 40., 800.), 0.);
    // track_len == thumb_len returns start_offset.
    assert_eq!(drag_offset(123., 10., 50., 20., 20., 800.), 123.);
}

#[test]
fn invalid_sizing_and_exhausted_tracks_never_emit_empty_bars() {
    let (dom, scroller) = scroller_dom(100., 80., 300., 400., 0., 0.);
    let layout = compute(&dom);
    for (thickness, min_thumb) in [
        (f32::INFINITY, 24.),
        (0., 24.),
        (10., f32::NAN),
        (10., -1.),
        (100., 24.),
    ] {
        let metrics = ScrollbarMetrics {
            thickness,
            min_thumb,
            ..Default::default()
        };
        assert_eq!(scrollbar_layout(&dom, &layout, scroller, metrics), None);
    }
    for (width, height) in [(0., 80.), (100., 0.)] {
        let mut collapsed = layout.clone();
        collapsed.nodes[scroller.index()].bounds = Rect::new(0., 0., width, height);
        assert_eq!(
            scrollbar_layout(&dom, &collapsed, scroller, ScrollbarMetrics::default()),
            None
        );
    }
    let (dom, scroller) = scroller_dom(14., 40., 300., 40., 42., 0.);
    let horizontal = scrollbar_layout(&dom, &compute(&dom), scroller, ScrollbarMetrics::default())
        .unwrap()
        .horizontal
        .unwrap();
    assert_eq!(horizontal.track, horizontal.thumb);
    assert_eq!(horizontal.offset, 42.);
}

#[test]
fn invalid_pointer_samples_and_page_metrics_preserve_the_clamped_offset() {
    let (dom, scroller) = scroller_dom(100., 200., 100., 1000., 0., 50.);
    let metrics = ScrollbarMetrics::default();
    let bar = scrollbar_layout(&dom, &compute(&dom), scroller, metrics)
        .unwrap()
        .vertical
        .unwrap();
    assert_eq!(
        page_offset(
            Bar {
                offset: f32::INFINITY,
                ..bar
            },
            true,
            metrics
        ),
        800.
    );
    assert_eq!(
        page_offset(
            Bar {
                viewport: f32::NAN,
                ..bar
            },
            true,
            metrics
        ),
        50.
    );
    assert_eq!(
        page_offset(
            bar,
            false,
            ScrollbarMetrics {
                page_fraction: f32::NAN,
                ..metrics
            }
        ),
        50.
    );
    assert_eq!(drag_offset(50., 0., 20., f32::NAN, 40., 800.), 50.);
    assert_eq!(drag_offset(f32::INFINITY, 0., 20., 200., 40., 800.), 800.);
    assert_eq!(drag_offset(50., f32::NAN, 20., 200., 40., 800.), 50.);
    assert_eq!(drag_offset(50., 0., 20., 200., 40., f32::INFINITY), 50.);
}
