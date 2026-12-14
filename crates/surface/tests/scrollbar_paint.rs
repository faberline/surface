use std::collections::BTreeMap;

use surface::{
    Color, DisplayList, Insets, InteractionState, LayoutEngine, Length, MicroDom, Node, PaintOp,
    Rect, Role, ScrollbarMetrics, ScrollbarPaint, ScrollbarPaintEntry, ScrollbarThumbState, Style,
    TextMeasurer,
};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size)
    }
}

fn compute(dom: &MicroDom, w: f32, h: f32) -> surface::ComputedDom {
    let mut engine = LayoutEngine::default();
    engine.compute(dom, w, h, &mut FixedMetrics).unwrap()
}

#[test]
fn non_scrolling_and_fitting_trees_match_legacy_output_byte_for_byte() {
    for clip in [false, true] {
        let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
        let box_id = dom
            .append(
                dom.root(),
                Node::new(Role::Group, "Box").id("box").styled(
                    Style::column()
                        .width(Length::Px(100.))
                        .height(Length::Px(200.))
                        .background(Color::rgb(240, 240, 240))
                        .clip(clip),
                ),
            )
            .unwrap();
        let child = dom
            .append(
                box_id,
                Node::new(Role::Group, "Child").styled(
                    Style::default()
                        .width(Length::Px(100.))
                        .height(Length::Px(150.))
                        .background(Color::rgb(200, 200, 200)),
                ),
            )
            .unwrap();

        let computed = compute(&dom, 300., 300.);
        let legacy = DisplayList::compile_with_interaction(
            &dom,
            &computed,
            None,
            &BTreeMap::new(),
            InteractionState::default(),
        );
        let mut paint = ScrollbarPaint::default();
        for id in [dom.root(), box_id, child] {
            paint.bars.insert(
                id,
                ScrollbarPaintEntry {
                    alpha: 255,
                    thumb_state: ScrollbarThumbState::Idle,
                },
            );
        }
        let with_bars = DisplayList::compile_with_scrollbars(
            &dom,
            &computed,
            None,
            &BTreeMap::new(),
            InteractionState::default(),
            &paint,
        );
        assert_eq!(with_bars, legacy);
        assert_eq!(
            serde_json::to_string(&with_bars).unwrap(),
            serde_json::to_string(&legacy).unwrap()
        );
    }
}

#[test]
fn empty_scrollbar_paint_leaves_overflowing_tree_unchanged() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let scroller = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "S").id("s").styled(
                Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(200.))
                    .clip(true),
            ),
        )
        .unwrap();
    dom.append(
        scroller,
        Node::new(Role::Group, "Tall").styled(
            Style::default()
                .width(Length::Px(100.))
                .height(Length::Px(1000.))
                .background(Color::rgb(100, 120, 140)),
        ),
    )
    .unwrap();

    let computed = compute(&dom, 300., 300.);
    let legacy = DisplayList::compile_with_interaction(
        &dom,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    let with_empty = DisplayList::compile_with_scrollbars(
        &dom,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
        &ScrollbarPaint::default(),
    );
    assert_eq!(with_empty, legacy);
}

#[test]
fn scrollbar_ops_order_clip_alpha_scaling_and_owner_attribution() {
    let fg = Color::rgb(10, 20, 30);
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let scroller = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "S").id("s").styled(
                Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(200.))
                    .background(Color::rgb(250, 250, 250))
                    .foreground(fg)
                    .clip(true),
            ),
        )
        .unwrap();
    let child = dom
        .append(
            scroller,
            Node::new(Role::Group, "Tall").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(1000.))
                    .background(Color::rgb(100, 110, 120)),
            ),
        )
        .unwrap();
    let sibling = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "After").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(40.))
                    .background(Color::rgb(200, 50, 50)),
            ),
        )
        .unwrap();

    let computed = compute(&dom, 300., 300.);
    let (legacy, _) = DisplayList::compile_attributed(
        &dom,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
    );
    assert_eq!(legacy.ops.len(), 3); // scroller bg, child bg, sibling bg

    // Alpha 0 adds no ops.
    let mut zero = ScrollbarPaint::default();
    zero.bars.insert(
        scroller,
        ScrollbarPaintEntry {
            alpha: 0,
            thumb_state: ScrollbarThumbState::Idle,
        },
    );
    let dl_zero = DisplayList::compile_with_scrollbars(
        &dom,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
        &zero,
    );
    assert_eq!(dl_zero, legacy);

    // Full alpha: track + thumb sit AFTER child and BEFORE sibling, owned by scroller.
    let mut full = ScrollbarPaint::default();
    full.bars.insert(
        scroller,
        ScrollbarPaintEntry {
            alpha: 255,
            thumb_state: ScrollbarThumbState::Idle,
        },
    );
    let (dl_full, owners) = DisplayList::compile_attributed_with_scrollbars(
        &dom,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
        &full,
    );
    assert_eq!(dl_full.ops.len(), 5);
    assert_eq!(owners, vec![scroller, child, scroller, scroller, sibling]);
    assert_eq!(
        dl_full.ops[2],
        PaintOp::Quad {
            rect: Rect::new(90., 0., 10., 200.),
            clip: Rect::new(0., 0., 100., 200.),
            radius: 5.,
            color: Color(10, 20, 30, 0x1F),
        }
    );
    assert_eq!(
        dl_full.ops[3],
        PaintOp::Quad {
            rect: Rect::new(90., 0., 10., 40.),
            clip: Rect::new(0., 0., 100., 200.),
            radius: 5.,
            color: Color(10, 20, 30, 0x80),
        }
    );

    // Alpha 128 halves both alphas with pinned integer rounding:
    // track: (0x1F * 128 + 127) / 255 = 16
    // thumb Idle: (0x80 * 128 + 127) / 255 = 64
    // thumb Hover: (0xB0 * 128 + 127) / 255 = 88
    // thumb Drag: (0xCC * 128 + 127) / 255 = 102
    for (state, expected_thumb_alpha) in [
        (ScrollbarThumbState::Idle, 64),
        (ScrollbarThumbState::Hover, 88),
        (ScrollbarThumbState::Drag, 102),
    ] {
        let mut half = ScrollbarPaint {
            metrics: ScrollbarMetrics::default(),
            bars: BTreeMap::new(),
        };
        half.bars.insert(
            scroller,
            ScrollbarPaintEntry {
                alpha: 128,
                thumb_state: state,
            },
        );
        let dl_half = DisplayList::compile_with_scrollbars(
            &dom,
            &computed,
            None,
            &BTreeMap::new(),
            InteractionState::default(),
            &half,
        );
        assert_eq!(
            dl_half.ops[2],
            PaintOp::Quad {
                rect: Rect::new(90., 0., 10., 200.),
                clip: Rect::new(0., 0., 100., 200.),
                radius: 5.,
                color: Color(10, 20, 30, 16),
            }
        );
        assert_eq!(
            dl_half.ops[3],
            PaintOp::Quad {
                rect: Rect::new(90., 0., 10., 40.),
                clip: Rect::new(0., 0., 100., 200.),
                radius: 5.,
                color: Color(10, 20, 30, expected_thumb_alpha),
            }
        );
    }
}

#[test]
fn fixed_scroller_and_nested_scrollers_paint_once_each_with_exact_clip() {
    let mut dom = MicroDom::new(Node::new(Role::Window, "Root").styled(Style::column()));
    let outer = dom
        .append(
            dom.root(),
            Node::new(Role::Group, "Outer").id("outer").styled(
                Style::column()
                    .width(Length::Px(200.))
                    .height(Length::Px(150.))
                    .clip(true),
            ),
        )
        .unwrap();
    let inner = dom
        .append(
            outer,
            Node::new(Role::Group, "Inner").id("inner").styled(
                Style::column()
                    .width(Length::Px(120.))
                    .height(Length::Px(200.))
                    .clip(true),
            ),
        )
        .unwrap();
    dom.append(
        inner,
        Node::new(Role::Group, "InnerContent").styled(
            Style::default()
                .width(Length::Px(120.))
                .height(Length::Px(600.)),
        ),
    )
    .unwrap();
    let fixed = dom
        .append(
            outer,
            Node::new(Role::Group, "FixedScroller").id("fixed").styled(
                Style::column()
                    .fixed(Insets {
                        left: Length::Px(220.),
                        top: Length::Px(10.),
                        right: Length::Auto,
                        bottom: Length::Auto,
                    })
                    .width(Length::Px(80.))
                    .height(Length::Px(100.))
                    .clip(true),
            ),
        )
        .unwrap();
    dom.append(
        fixed,
        Node::new(Role::Group, "FixedContent").styled(
            Style::default()
                .width(Length::Px(80.))
                .height(Length::Px(400.)),
        ),
    )
    .unwrap();

    let computed = compute(&dom, 320., 200.);
    let mut paint = ScrollbarPaint::default();
    for id in [outer, inner, fixed] {
        paint.bars.insert(
            id,
            ScrollbarPaintEntry {
                alpha: 255,
                thumb_state: ScrollbarThumbState::Idle,
            },
        );
    }
    let (dl, owners) = DisplayList::compile_attributed_with_scrollbars(
        &dom,
        &computed,
        None,
        &BTreeMap::new(),
        InteractionState::default(),
        &paint,
    );

    // 3 scrollers * 2 quads (track + thumb) = 6 ops, inner -> outer -> fixed order.
    assert_eq!(dl.ops.len(), 6);
    assert_eq!(owners, vec![inner, inner, outer, outer, fixed, fixed]);

    // Inner scroller is clipped to outer's 200x150 viewport!
    assert_eq!(dl.ops[0].clip(), Rect::new(0., 0., 120., 150.));
    // Outer scroller is clipped to its own 200x150 bounds.
    assert_eq!(dl.ops[2].clip(), Rect::new(0., 0., 200., 150.));
    // Fixed scroller escapes outer's clip and clips to its own fixed rect.
    assert_eq!(dl.ops[4].clip(), Rect::new(220., 10., 80., 100.));
}
