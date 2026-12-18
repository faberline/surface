use surface::{
    DisplayList, ExtendedPaintOp, Length, Node, PaintOp, Rect, Role, Style, TextMeasurer,
};
use surface_app::{
    Application, DisplayContrast, EditKey, Event, FocusNavigation, HorizontalDrag, Key, KeyPress,
    Modifiers, Runtime, ScrollInput, VerticalDrag, View,
};
use surface_material::{
    shape::{self, LayoutDirection},
    CarouselControlOptions, CarouselInput, CarouselItem, CarouselKind, CarouselLayout,
    CarouselNavigationOptions, CarouselOptions, CarouselOrientation, CarouselPaginationOptions,
    CarouselState, Theme,
};

fn options(kind: CarouselKind) -> CarouselOptions<'static> {
    CarouselOptions {
        id: "carousel",
        name: "精選專案",
        kind,
        orientation: if kind == CarouselKind::FullScreen {
            CarouselOrientation::Vertical
        } else {
            CarouselOrientation::Horizontal
        },
        direction: LayoutDirection::LeftToRight,
        viewport: (320., 184.),
        preferred_item_extent: 176.,
        reduced_motion: false,
    }
}

fn approximate(a: f32, b: f32) {
    assert!((a - b).abs() < 0.01, "{a} != {b}");
}

#[test]
fn contained_keylines_keep_padding_peeks_and_full_size_artwork() {
    let multi = CarouselLayout::new(options(CarouselKind::MultiBrowse), &[1.; 8]);
    let at_start = multi.slots(0.);
    let [large, medium, small, next, ..] = at_start.as_slice() else {
        unreachable!()
    };
    assert_eq!(large.bounds.x, 16.);
    assert_eq!(large.bounds.y, 8.);
    assert!(large.bounds.width > medium.bounds.width);
    assert!(medium.bounds.width > small.bounds.width);
    assert!((40. ..=56.).contains(&small.bounds.width));
    approximate(medium.bounds.x - (large.bounds.x + large.bounds.width), 8.);
    approximate(small.bounds.x - (medium.bounds.x + medium.bounds.width), 8.);
    approximate(small.bounds.x + small.bounds.width, 304.);
    assert_eq!(next.bounds.width, 0.);
    approximate(medium.artwork.width, large.artwork.width);
    approximate(small.artwork.width, large.artwork.width);
    let during = multi.slots(multi.item_offset(1).unwrap() / 2.);
    assert!(during[0].bounds.width < large.bounds.width);
    assert!(during[1].bounds.width > medium.bounds.width);
    assert_eq!(during[1].artwork.width, medium.artwork.width);
    assert!(during[1].artwork.x != medium.artwork.x);
    assert_eq!(multi.nearest_index(multi.max_offset()), Some(7));
    let end = multi.slots(multi.max_offset());
    approximate(end[7].bounds.x + end[7].bounds.width, 304.);

    let start = CarouselLayout::new(options(CarouselKind::HeroStart), &[1.; 6]);
    let frame = start.slots(0.);
    assert_eq!(frame[0].bounds.x, 16.);
    assert!(frame[0].bounds.width > frame[1].bounds.width * 2.);
    approximate(frame[1].bounds.x + frame[1].bounds.width, 304.);
    let center = CarouselLayout::new(options(CarouselKind::HeroCenter), &[1.; 6]);
    let frame = center.slots(center.item_offset(2).unwrap());
    assert!((40. ..=56.).contains(&frame[1].bounds.width));
    assert_eq!(frame[1].bounds.width, frame[3].bounds.width);
    approximate(frame[2].bounds.x + frame[2].bounds.width / 2., 160.);
    for (width, height) in [(960., 184.), (1100., 266.)] {
        for reduced_motion in [false, true] {
            let mut config = options(CarouselKind::HeroCenter);
            config.viewport = (width, height);
            config.reduced_motion = reduced_motion;
            let layout = CarouselLayout::new(config, &[1.; 12]);
            let item = layout.slots(layout.item_offset(5).unwrap())[5];
            approximate(item.bounds.x + item.bounds.width / 2., width / 2.);
            assert!(item.bounds.width <= (height - 16.) * 2.);
        }
    }
}

#[test]
fn uncontained_layout_bleeds_preserves_sizes_and_mirrors_physical_edges() {
    let mut config = options(CarouselKind::Uncontained);
    config.preferred_item_extent = 120.;
    let ltr = CarouselLayout::new(config, &[1.; 6]);
    let start = ltr.slots(0.);
    assert_eq!(start[0].bounds, Rect::new(16., 8., 120., 168.));
    assert_eq!(start[1].bounds.x, 144.);
    assert_eq!(start[2].bounds.width, 48.);
    assert_eq!(start[2].artwork.width, 120.);
    assert_eq!(ltr.slots(30.)[0].bounds, Rect::new(0., 8., 106., 168.));
    let end = ltr.slots(ltr.max_offset());
    approximate(end[5].bounds.x + end[5].bounds.width, 320.);
    config.direction = LayoutDirection::RightToLeft;
    let rtl = CarouselLayout::new(config, &[1.; 6]);
    for (left, right) in ltr.slots(60.).iter().zip(rtl.slots(60.)) {
        if left.bounds.width > 0. {
            assert_eq!(left.bounds.width, right.bounds.width);
            approximate(left.bounds.x, 320. - right.bounds.x - right.bounds.width);
        }
    }
    config.kind = CarouselKind::UncontainedMultiAspectRatio;
    config.viewport.0 = 800.;
    let varied = CarouselLayout::new(config, &[0.1, 1., 20., f32::NAN]).slots(0.);
    approximate(varied[0].artwork.width / 168., 9. / 16.);
    approximate(varied[1].artwork.width / 168., 1.);
    approximate(varied[2].artwork.width / 168., 16. / 9.);
    approximate(varied[3].artwork.width / 168., 1.);
}

#[test]
fn full_screen_and_reduced_motion_use_static_sizes() {
    let mut config = options(CarouselKind::FullScreen);
    config.viewport = (320., 560.);
    let full = CarouselLayout::new(config, &[1.; 3]);
    assert_eq!(full.slots(0.)[0].bounds, Rect::new(0., 0., 320., 560.));
    assert_eq!(full.slots(0.)[1].bounds.height, 0.);
    assert_eq!(full.item_offset(1), Some(576.));
    assert_eq!(full.slots(576.)[1].bounds, Rect::new(0., 0., 320., 560.));
    let mut state = CarouselState::default();
    state.apply(
        CarouselInput::VerticalDrag(VerticalDrag::End {
            delta_y: -300.,
            velocity_y: -4_000.,
        }),
        &full,
    );
    state.advance(Some(0.), true, &full);
    assert_eq!(
        state.active_index(&full),
        Some(1),
        "a fullscreen fling moves one page"
    );

    for kind in [
        CarouselKind::MultiBrowse,
        CarouselKind::HeroStart,
        CarouselKind::HeroCenter,
    ] {
        let mut config = options(kind);
        config.reduced_motion = true;
        let layout = CarouselLayout::new(config, &[1.; 7]);
        let initial = layout.slots(0.);
        if kind == CarouselKind::HeroCenter {
            approximate(initial[0].bounds.x + initial[0].bounds.width / 2., 160.);
        } else {
            assert_eq!(initial[0].bounds.x, 16.);
        }
        let drag = initial[0].artwork.x + 12.;
        let during = layout.slots(drag);
        assert_eq!(during[0].bounds.x, 0.);
        for (before, after) in initial.iter().zip(during) {
            assert_eq!(before.artwork.width, after.artwork.width);
            assert_eq!(after.artwork.x, before.artwork.x - drag);
        }
        assert!(initial[1].bounds.width > 0.);
    }
}

#[test]
fn keyboard_focus_strokes_three_dp_with_two_dp_outside_the_carousel_item() {
    let mut runtime = Runtime::new(Demo {
        state: CarouselState::default(),
        direction: LayoutDirection::LeftToRight,
        kind: CarouselKind::HeroStart,
        controls: None,
        disable_all: false,
        presses: 0,
    })
    .unwrap();
    runtime.render(320., 220., &mut Metrics).unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    let list = runtime.render(320., 220., &mut Metrics).unwrap();
    let card = runtime.dom().by_id("item-0").unwrap();
    let bounds = runtime.computed().unwrap().nodes[card.index()].bounds;
    let ring = Rect::new(
        bounds.x - 5.,
        bounds.y - 5.,
        bounds.width + 10.,
        bounds.height + 10.,
    );
    assert!(list.ops.iter().any(|op| matches!(
        op,
        PaintOp::Stroke { rect, width: 3., color, .. }
            if *rect == ring && *color == Theme::dark().colors.secondary
    )));
}

#[test]
fn empty_and_thin_viewports_do_not_make_phantom_items_or_nonfinite_geometry() {
    for viewport in [(f32::NAN, 300.), (300., 0.), (44., 18.), (12., 4.)] {
        let mut config = options(CarouselKind::MultiBrowse);
        config.viewport = viewport;
        config.preferred_item_extent = f32::NAN;
        let layout = CarouselLayout::new(config, &[1., 1.]);
        assert!(layout.max_offset().is_finite());
        assert!(layout.slots(f32::INFINITY).iter().all(|slot| {
            [
                slot.bounds.x,
                slot.bounds.y,
                slot.bounds.width,
                slot.bounds.height,
            ]
            .into_iter()
            .all(f32::is_finite)
        }));
        if !viewport.0.is_finite() || viewport.1 == 0. {
            assert_eq!(layout.item_count(), 0);
        }
    }
    let empty = CarouselLayout::new(options(CarouselKind::HeroCenter), &[]);
    assert_eq!(empty.nearest_index(f32::NAN), None);
    let mut state = CarouselState::default();
    assert!(!state.apply(CarouselInput::GoTo(0), &empty));
}

#[test]
fn wheel_settles_drag_cancels_and_explicit_targets_survive_shared_offsets() {
    let layout = CarouselLayout::new(options(CarouselKind::MultiBrowse), &[1.; 7]);
    let mut state = CarouselState::default();
    let step = layout.item_offset(1).unwrap();
    assert!(state.apply(CarouselInput::Wheel(step * 0.7), &layout));
    assert!(state.advance(Some(0.), false, &layout).request_next);
    assert_eq!(state.offset(), step * 0.7);
    assert!(state.advance(Some(92.), false, &layout).request_next);
    let midway = state.advance(Some(150.), false, &layout);
    assert!(midway.rebuild && midway.request_next);
    assert!(state.offset() > step * 0.7 && state.offset() < step);
    assert!(!state.advance(Some(600.), false, &layout).request_next);
    assert_eq!(state.offset(), step);
    state.apply(
        CarouselInput::HorizontalDrag(HorizontalDrag::Move { delta_x: -80. }),
        &layout,
    );
    assert!(state.dragging());
    assert!(state.offset() > step);
    assert!(state.apply(
        CarouselInput::HorizontalDrag(HorizontalDrag::Cancel),
        &layout
    ));
    state.advance(None, true, &layout);
    assert!(!state.dragging());
    assert_eq!(state.offset(), step);

    let mut config = options(CarouselKind::Uncontained);
    config.preferred_item_extent = 120.;
    let free = CarouselLayout::new(config, &[1.; 6]);
    assert_eq!(free.item_offset(4), free.item_offset(5));
    state = CarouselState::default();
    state.apply(CarouselInput::Wheel(37.), &free);
    state.apply(
        CarouselInput::HorizontalDrag(HorizontalDrag::Move { delta_x: -70. }),
        &free,
    );
    state.apply(CarouselInput::HorizontalDrag(HorizontalDrag::Cancel), &free);
    state.advance(None, true, &free);
    assert_eq!(state.offset(), 37.);
    assert!(state.apply(CarouselInput::Focus(5), &free));
    assert_eq!(state.offset(), free.max_offset());
    assert_eq!(state.active_index(&free), Some(5));
    assert!(state.apply(CarouselInput::GoTo(1), &free));
    assert_eq!(state.target_index(&free), Some(1));
    assert_eq!(state.active_index(&free), Some(4));
    assert!(state.apply(
        CarouselInput::GoTo(state.target_index(&free).unwrap() + 1),
        &free
    ));
    assert_eq!(state.target_index(&free), Some(2));
    state.advance(None, true, &free);
    assert_eq!(state.active_index(&free), Some(2));

    let hero = CarouselLayout::new(options(CarouselKind::HeroStart), &[1.; 7]);
    state = CarouselState::default();
    let step = hero.item_offset(1).unwrap();
    state.apply(CarouselInput::Wheel(step * 0.3), &hero);
    assert!(state.advance(Some(0.), true, &hero).request_next);
    state.apply(CarouselInput::Wheel(step * 0.3), &hero);
    assert!(state.advance(Some(30.), true, &hero).request_next);
    assert_eq!(state.offset(), step * 0.6);
    state.apply(CarouselInput::Wheel(step * 3.), &hero);
    assert_eq!(
        state.offset(),
        step,
        "one continuous hero gesture moves at most one item"
    );
    state.advance(Some(60.), true, &hero);
    assert!(!state.advance(Some(160.), true, &hero).request_next);
    assert_eq!(state.active_index(&hero), Some(1));
}

#[test]
fn carousel_settle_uses_material_emphasized_path_in_both_directions() {
    let layout = CarouselLayout::new(options(CarouselKind::HeroStart), &[1.; 6]);
    let step = layout.item_offset(1).unwrap();
    let mut state = CarouselState::default();
    assert!(state.apply(CarouselInput::GoTo(1), &layout));
    assert!(state.advance(Some(100.), false, &layout).request_next);
    assert_eq!(state.target_index(&layout), Some(1));

    for (fraction, eased) in [(0.1, 0.09347987), (0.166666, 0.4), (0.3, 0.8404686)] {
        let update = state.advance(Some(100. + 300. * fraction), false, &layout);
        assert!(update.request_next);
        approximate(state.offset(), step * eased);
        assert_eq!(state.target_index(&layout), Some(1));
    }
    assert!(!state.advance(Some(400.), false, &layout).request_next);
    assert_eq!(state.offset(), step);
    assert_eq!(state.active_index(&layout), Some(1));

    assert!(state.apply(CarouselInput::GoTo(0), &layout));
    assert!(state.advance(Some(500.), false, &layout).request_next);
    state.advance(Some(590.), false, &layout);
    approximate(state.offset(), step * (1. - 0.8404686));
    assert_eq!(state.target_index(&layout), Some(0));

    assert!(state.apply(CarouselInput::GoTo(1), &layout));
    state.advance(Some(600.), true, &layout);
    assert_eq!(state.offset(), step);
    assert_eq!(state.active_index(&layout), Some(1));
    assert!(!state.advance(Some(700.), false, &layout).request_next);
}

struct Demo {
    state: CarouselState,
    direction: LayoutDirection,
    kind: CarouselKind,
    controls: Option<CarouselControlOptions<'static>>,
    disable_all: bool,
    presses: usize,
}

#[derive(Clone)]
enum Message {
    Scroll(CarouselInput),
    Press,
    DisableAll(bool),
    FinishMotion,
}

impl Demo {
    fn config(&self) -> CarouselOptions<'static> {
        let mut config = options(self.kind);
        config.direction = self.direction;
        config
    }
}

impl Application for Demo {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Scroll(input) => {
                let layout = CarouselLayout::new(self.config(), &[1.; 6]);
                self.state.apply(input, &layout);
            }
            Message::Press => self.presses += 1,
            Message::DisableAll(disabled) => self.disable_all = disabled,
            Message::FinishMotion => {
                let layout = CarouselLayout::new(self.config(), &[1.; 6]);
                self.state.advance(None, true, &layout);
            }
        }
    }

    fn view(&self) -> View<Message> {
        let config = self.config();
        let layout = CarouselLayout::new(config, &[1.; 6]);
        let items = (0..6)
            .map(|index| CarouselItem {
                id: format!("item-{index}"),
                label: format!("鐵道探索，第 {} 項，共六項", index + 1),
                aspect_ratio: 1.,
                content: View::new(
                    Node::new(Role::Group, "").styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .height(Length::Percent(1.))
                            .background(Theme::dark().colors.primary_container),
                    ),
                ),
                on_activate: Message::Press,
                disabled: self.disable_all || index == 1,
            })
            .collect();
        let carousel = if let Some(controls) = self.controls {
            Theme::dark().carousel_with_controls(
                config,
                &layout,
                &self.state,
                items,
                controls,
                Message::Scroll,
            )
        } else {
            Theme::dark().carousel(config, &layout, &self.state, items, Message::Scroll)
        };
        View::new(Node::new(Role::Window, "Projects")).children([carousel])
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}

fn key(runtime: &mut Runtime<Demo>, key: EditKey) {
    runtime
        .dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false,
        })
        .unwrap();
    runtime.render(320., 220., &mut Metrics).unwrap();
}

#[test]
fn keyboard_reveals_offscreen_items_without_activating_and_mirrors_rtl() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut runtime = Runtime::new(Demo {
            state: CarouselState::default(),
            direction,
            kind: CarouselKind::MultiBrowse,
            controls: None,
            disable_all: false,
            presses: 0,
        })
        .unwrap();
        runtime.render(320., 220., &mut Metrics).unwrap();
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        assert_eq!(runtime.focused(), Some("item-0"));
        let last = runtime.dom().by_id("item-5").unwrap();
        assert!(runtime
            .accessibility_frame()
            .unwrap()
            .activation_target(last)
            .is_none());
        key(
            &mut runtime,
            if direction == LayoutDirection::LeftToRight {
                EditKey::Right
            } else {
                EditKey::Left
            },
        );
        assert_eq!(runtime.focused(), Some("item-2"));
        key(&mut runtime, EditKey::End);
        assert_eq!(runtime.focused(), Some("item-5"));
        assert_eq!(runtime.app().presses, 0);
        let last = runtime.dom().by_id("item-5").unwrap();
        let item = runtime.dom().get(last).unwrap();
        assert_eq!(item.name(), "鐵道探索，第 6 項，共六項");
        assert_eq!(item.style().corner_radii(), shape::EXTRA_LARGE);
        assert!(runtime
            .accessibility_frame()
            .unwrap()
            .activation_target(last)
            .is_some());
        runtime.dispatch(Event::Activate).unwrap();
        assert_eq!(runtime.app().presses, 1);
        key(&mut runtime, EditKey::Home);
        assert_eq!(runtime.focused(), Some("item-0"));
        key(&mut runtime, EditKey::PageDown);
        assert_eq!(runtime.focused(), Some("item-2"));
    }
}

#[test]
fn runtime_scopes_round_each_visible_card_and_preserve_the_uncontained_contour() {
    for kind in [
        CarouselKind::MultiBrowse,
        CarouselKind::Uncontained,
        CarouselKind::UncontainedMultiAspectRatio,
        CarouselKind::HeroStart,
        CarouselKind::HeroCenter,
        CarouselKind::FullScreen,
    ] {
        for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
            let demo = Demo {
                state: CarouselState::default(),
                direction,
                kind,
                controls: None,
                disable_all: false,
                presses: 0,
            };
            let layout = CarouselLayout::new(demo.config(), &[1.; 6]);
            let mut runtime = Runtime::new(demo).unwrap();
            let list = runtime.render_extended(320., 220., &mut Metrics).unwrap();
            let scopes: Vec<_> = list
                .ops()
                .iter()
                .filter_map(|op| match op {
                    ExtendedPaintOp::BeginRoundedClip { rect, clip, radius } => {
                        Some((*rect, *clip, *radius))
                    }
                    _ => None,
                })
                .collect();
            if kind == CarouselKind::FullScreen {
                assert!(scopes.is_empty());
                continue;
            }
            let uncontained = matches!(
                kind,
                CarouselKind::Uncontained | CarouselKind::UncontainedMultiAspectRatio
            );
            let slots: Vec<_> = layout
                .slots(0.)
                .into_iter()
                .enumerate()
                .filter(|(_, slot)| slot.bounds.width > 0. && slot.bounds.height > 0.)
                .collect();
            assert_eq!(scopes.len(), slots.len());
            if uncontained {
                assert!(slots
                    .iter()
                    .any(|(_, slot)| slot.artwork.width > slot.bounds.width));
            }
            for ((rect, clip, radius), (index, slot)) in scopes.into_iter().zip(slots) {
                let id = runtime.dom().by_id(&format!("item-{index}")).unwrap();
                let measured = runtime.computed().unwrap().nodes[id.index()].bounds;
                if uncontained {
                    let expected = slot.artwork;
                    // Layout rounds the position and both ends of a length.
                    assert!((rect.x - expected.x).abs() <= 1.);
                    assert!((rect.y - expected.y).abs() <= 1.);
                    assert!((rect.width - expected.width).abs() <= 1.);
                    assert!((rect.height - expected.height).abs() <= 1.);
                    assert!((rect.intersect(clip).width - measured.width).abs() <= 1.);
                } else {
                    assert_eq!(rect, measured);
                }
                assert_eq!(radius, shape::EXTRA_LARGE.top_left);
            }
        }
    }
}

fn hero_demo(direction: LayoutDirection) -> Demo {
    Demo {
        state: CarouselState::default(),
        direction,
        kind: CarouselKind::HeroStart,
        controls: Some(CarouselControlOptions {
            previous_id: "hero-prev",
            previous_label: "Previous project",
            next_id: "hero-next",
            next_label: "Next project",
        }),
        disable_all: false,
        presses: 0,
    }
}

fn hero_control<'a>(runtime: &'a Runtime<Demo>, id: &str) -> &'a Node {
    let dom = runtime.dom();
    dom.get(dom.by_id(id).unwrap()).unwrap()
}

#[test]
fn hero_controls_skip_disabled_items_disable_at_ends_and_transfer_focus() {
    let mut runtime = Runtime::new(hero_demo(LayoutDirection::LeftToRight)).unwrap();
    runtime.render(320., 300., &mut Metrics).unwrap();
    assert!(hero_control(&runtime, "hero-prev").is_disabled());
    assert!(runtime.activate("hero-prev").is_err());
    assert!(!hero_control(&runtime, "hero-next").is_disabled());
    assert_eq!(
        hero_control(&runtime, "hero-prev").name(),
        "Previous project"
    );
    assert_eq!(hero_control(&runtime, "hero-next").name(), "Next project");

    runtime.activate("hero-next").unwrap();
    assert_eq!(
        runtime
            .app()
            .state
            .target_index(&CarouselLayout::new(runtime.app().config(), &[1.; 6],)),
        Some(2),
        "next skips disabled item 1"
    );
    assert_eq!(runtime.focused(), Some("hero-next"));

    for _ in 0..3 {
        runtime.activate("hero-next").unwrap();
    }
    assert_eq!(runtime.focused(), Some("hero-prev"));
    let layout = CarouselLayout::new(runtime.app().config(), &[1.; 6]);
    assert_eq!(runtime.app().state.target_index(&layout), Some(5));
    assert!(!hero_control(&runtime, "hero-prev").is_disabled());
    assert!(hero_control(&runtime, "hero-next").is_disabled());

    runtime.activate("hero-prev").unwrap();
    let layout = CarouselLayout::new(runtime.app().config(), &[1.; 6]);
    assert_eq!(runtime.app().state.target_index(&layout), Some(4));
    assert_eq!(runtime.focused(), Some("hero-prev"));
}

#[test]
fn unavailable_control_fallback_does_not_keep_keyboard_focus() {
    let mut runtime = Runtime::new(hero_demo(LayoutDirection::LeftToRight)).unwrap();
    runtime.render(320., 300., &mut Metrics).unwrap();
    runtime.activate("hero-next").unwrap();
    assert_eq!(runtime.focused(), Some("hero-next"));
    runtime.apply(Message::DisableAll(true)).unwrap();
    assert!(hero_control(&runtime, "hero-prev").is_disabled());
    assert!(hero_control(&runtime, "hero-next").is_disabled());
    assert_eq!(runtime.focused(), None);
}

#[derive(Clone)]
enum PaginationMessage {
    Page(CarouselInput),
    Item(usize),
}

struct PaginationDemo {
    state: CarouselState,
    kind: CarouselKind,
    direction: LayoutDirection,
    viewport_width: f32,
    item_count: usize,
    disabled_item: Option<usize>,
    pages: Vec<usize>,
    activations: Vec<usize>,
}

impl PaginationDemo {
    fn config(&self) -> CarouselOptions<'static> {
        let mut config = options(self.kind);
        config.direction = self.direction;
        config.viewport = (self.viewport_width, 180.);
        config
    }

    fn items(&self) -> Vec<CarouselItem<PaginationMessage>> {
        (0..self.item_count)
            .map(|index| CarouselItem {
                id: format!("item-{index}"),
                label: format!("Project {}, of {}", index + 1, self.item_count),
                aspect_ratio: 1.,
                content: View::new(Node::new(Role::Group, "Artwork")),
                on_activate: PaginationMessage::Item(index),
                disabled: self.disabled_item == Some(index),
            })
            .collect()
    }
}

impl Application for PaginationDemo {
    type Message = PaginationMessage;

    fn update(&mut self, message: PaginationMessage) {
        match message {
            PaginationMessage::Page(input) => {
                if let CarouselInput::GoTo(index) = input {
                    self.pages.push(index);
                }
                let layout = CarouselLayout::new(self.config(), &vec![1.; self.item_count]);
                self.state.apply(input, &layout);
            }
            PaginationMessage::Item(index) => self.activations.push(index),
        }
    }

    fn view(&self) -> View<PaginationMessage> {
        let config = self.config();
        let layout = CarouselLayout::new(config, &vec![1.; self.item_count]);
        let carousel = Theme::light().carousel(
            config,
            &layout,
            &self.state,
            self.items(),
            PaginationMessage::Page,
        );
        let dots = Theme::light().carousel_pagination(
            &layout,
            &self.state,
            &self.items(),
            CarouselPaginationOptions {
                id: "pagination",
                label: "Carousel pages",
            },
            PaginationMessage::Page,
        );
        let children = std::iter::once(carousel).chain(dots);
        View::new(Node::new(Role::Window, "Carousel pagination")).children(children)
    }
}

fn pagination_demo(
    kind: CarouselKind,
    direction: LayoutDirection,
    item_count: usize,
    disabled_item: Option<usize>,
) -> PaginationDemo {
    PaginationDemo {
        state: CarouselState::default(),
        kind,
        direction,
        viewport_width: 320.,
        item_count,
        disabled_item,
        pages: Vec::new(),
        activations: Vec::new(),
    }
}

fn render_pagination(demo: PaginationDemo) -> Runtime<PaginationDemo> {
    let mut runtime = Runtime::new(demo).unwrap();
    runtime.render(320., 300., &mut Metrics).unwrap();
    runtime
}

fn pagination_dot(runtime: &Runtime<PaginationDemo>, index: usize) -> &Node {
    let dom = runtime.dom();
    dom.get(dom.by_id(&format!("pagination-dot-item-{index}")).unwrap())
        .unwrap()
}

#[test]
fn pagination_is_optional_and_only_supports_hero_and_full_screen() {
    for kind in [
        CarouselKind::MultiBrowse,
        CarouselKind::Uncontained,
        CarouselKind::UncontainedMultiAspectRatio,
    ] {
        let runtime =
            render_pagination(pagination_demo(kind, LayoutDirection::LeftToRight, 6, None));
        assert!(runtime.dom().by_id("pagination").is_none(), "{kind:?}");
    }
    for kind in [
        CarouselKind::HeroStart,
        CarouselKind::HeroCenter,
        CarouselKind::FullScreen,
    ] {
        for count in [0, 1] {
            let runtime = render_pagination(pagination_demo(
                kind,
                LayoutDirection::LeftToRight,
                count,
                None,
            ));
            assert!(
                runtime.dom().by_id("pagination").is_none(),
                "{kind:?} {count}"
            );
        }
    }
}

#[test]
fn pagination_wraps_centered_in_rtl_and_keeps_logical_tab_order() {
    let runtime = render_pagination(pagination_demo(
        CarouselKind::HeroCenter,
        LayoutDirection::RightToLeft,
        7,
        None,
    ));
    let dom = runtime.dom();
    let root = dom.get(dom.by_id("pagination").unwrap()).unwrap();
    assert!(root.is_row_reversed());
    assert_eq!(root.name(), "Carousel pages");
    let computed = runtime.computed().unwrap();
    let root_bounds = computed.nodes[dom.by_id("pagination").unwrap().index()].bounds;
    let bounds: Vec<_> = (0..7)
        .map(|index| {
            let id = dom.by_id(&format!("pagination-dot-item-{index}")).unwrap();
            let node = dom.get(id).unwrap();
            assert_eq!(node.role(), Role::Button);
            assert!(node.is_focusable());
            let bounds = computed.nodes[id.index()].bounds;
            assert_eq!((bounds.width, bounds.height), (48., 48.));
            assert!(
                bounds.x >= root_bounds.x
                    && bounds.x + bounds.width <= root_bounds.x + root_bounds.width
            );
            (node.name().to_owned(), bounds)
        })
        .collect();
    assert_eq!(bounds[0].0, "Project 1, of 7");
    assert_eq!(bounds[1].0, "Project 2, of 7");
    assert!(bounds[0].1.y == bounds[5].1.y);
    assert!(bounds[6].1.y > bounds[0].1.y);
    assert!(
        bounds[0].1.x > bounds[1].1.x,
        "logical item 1 is at the RTL start"
    );
    assert!((bounds[6].1.x + 24. - root_bounds.width / 2.).abs() < 0.01);
}

#[test]
fn fullscreen_pagination_row_mirrors_rtl_even_when_the_carousel_scrolls_vertically() {
    let runtime = render_pagination(pagination_demo(
        CarouselKind::FullScreen,
        LayoutDirection::RightToLeft,
        5,
        None,
    ));
    let dom = runtime.dom();
    let root = dom.get(dom.by_id("pagination").unwrap()).unwrap();
    assert!(root.is_row_reversed());
    let computed = runtime.computed().unwrap();
    let bounds: Vec<_> = (0..5)
        .map(|index| {
            let id = dom.by_id(&format!("pagination-dot-item-{index}")).unwrap();
            computed.nodes[id.index()].bounds
        })
        .collect();
    for pair in bounds.windows(2) {
        assert!(pair[0].x > pair[1].x, "logical order mirrors in RTL");
        assert_eq!(pair[0].y, pair[1].y, "pagination stays horizontal");
    }
}

#[test]
fn pagination_pointer_and_keyboard_navigation_do_not_activate_items() {
    let mut runtime = render_pagination(pagination_demo(
        CarouselKind::HeroStart,
        LayoutDirection::LeftToRight,
        6,
        None,
    ));
    assert_eq!(pagination_dot(&runtime, 0).is_current_page(), Some(true));
    assert_eq!(pagination_dot(&runtime, 3).is_current_page(), Some(false));

    let dot = runtime.dom().by_id("pagination-dot-item-3").unwrap();
    let bounds = runtime.computed().unwrap().nodes[dot.index()].bounds;
    let point = (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.);
    runtime
        .dispatch(Event::PointerDown {
            x: point.0,
            y: point.1,
        })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp {
            x: point.0,
            y: point.1,
        })
        .unwrap();
    assert_eq!(runtime.app().pages, [3]);
    assert!(runtime.app().activations.is_empty());
    let layout = CarouselLayout::new(runtime.app().config(), &[1.; 6]);
    assert_eq!(runtime.app().state.target_index(&layout), Some(3));

    for key in [Key::Enter, Key::Space] {
        runtime.render(320., 300., &mut Metrics).unwrap();
        let id = runtime.dom().by_id("pagination-dot-item-5").unwrap();
        let target = runtime
            .accessibility_frame()
            .unwrap()
            .focus_target(id)
            .unwrap();
        runtime.accessibility_focus(&target).unwrap();
        runtime.render(320., 300., &mut Metrics).unwrap();
        let id = runtime.dom().by_id("pagination-dot-item-5").unwrap();
        let target = runtime
            .accessibility_frame()
            .unwrap()
            .focus_target(id)
            .unwrap();
        let press = KeyPress::new(key.clone(), Modifiers::default());
        assert!(runtime
            .accessibility_key(&target, &press, Event::Activate)
            .unwrap());
        runtime.key_released(&key);
        assert_eq!(runtime.app().pages.last(), Some(&5));
        assert!(runtime.app().activations.is_empty());
    }

    runtime.activate("item-0").unwrap();
    assert_eq!(runtime.app().activations, [0]);
    assert_eq!(runtime.app().pages, [3, 5, 5]);
}

#[test]
fn disabled_pagination_keeps_its_name_without_focus_or_action() {
    let mut runtime = render_pagination(pagination_demo(
        CarouselKind::HeroCenter,
        LayoutDirection::LeftToRight,
        6,
        Some(1),
    ));
    let dot = pagination_dot(&runtime, 1);
    assert_eq!(dot.role(), Role::Button);
    assert_eq!(dot.name(), "Project 2, of 6");
    assert!(dot.is_disabled());
    assert!(!dot.is_focusable());
    assert_eq!(
        runtime
            .accessibility_frame()
            .unwrap()
            .focus_target(runtime.dom().by_id("pagination-dot-item-1").unwrap()),
        None
    );
    assert!(runtime.activate("pagination-dot-item-1").is_err());
    assert!(runtime.app().pages.is_empty());
    assert!(runtime.app().activations.is_empty());
}

#[test]
fn pagination_focus_paints_a_primary_ring_separate_from_the_selected_dot() {
    let mut runtime = render_pagination(pagination_demo(
        CarouselKind::FullScreen,
        LayoutDirection::LeftToRight,
        5,
        None,
    ));
    let id = runtime.dom().by_id("pagination-dot-item-0").unwrap();
    let target = runtime
        .accessibility_frame()
        .unwrap()
        .focus_target(id)
        .unwrap();
    runtime.accessibility_focus(&target).unwrap();
    runtime.render(320., 300., &mut Metrics).unwrap();
    let id = runtime.dom().by_id("pagination-dot-item-0").unwrap();
    let focused = DisplayList::compile(runtime.dom(), runtime.computed().unwrap(), Some(id));
    assert!(focused.ops.iter().any(|op| matches!(
        op,
        PaintOp::Stroke { width: 3., color, .. }
            if *color == Theme::light().colors.primary
    )));
    assert!(focused.ops.iter().any(|op| matches!(
        op,
        PaintOp::Stroke { rect, width: 2., color, .. }
            if rect.width == 8. && rect.height == 8. && *color == Theme::light().colors.outline
    )));
    assert!(focused.ops.iter().any(|op| matches!(
        op,
        PaintOp::Quad { rect, color, .. } | PaintOp::Shape { rect, color, .. }
            if rect.width == 10. && rect.height == 10. && *color == Theme::light().colors.primary
    )));
    assert_eq!(pagination_dot(&runtime, 0).is_current_page(), Some(true));
}

#[test]
fn hero_control_order_mirrors_horizontally_and_nonhero_has_no_controls() {
    for direction in [LayoutDirection::LeftToRight, LayoutDirection::RightToLeft] {
        let mut runtime = Runtime::new(hero_demo(direction)).unwrap();
        runtime.render(320., 300., &mut Metrics).unwrap();
        runtime
            .apply(Message::Scroll(CarouselInput::GoTo(2)))
            .unwrap();
        let (first, second) = if direction == LayoutDirection::LeftToRight {
            ("hero-prev", "hero-next")
        } else {
            ("hero-next", "hero-prev")
        };
        runtime.render(320., 300., &mut Metrics).unwrap();
        let id = runtime.dom().by_id(first).unwrap();
        let target = runtime
            .accessibility_frame()
            .unwrap()
            .focus_target(id)
            .unwrap();
        runtime.accessibility_focus(&target).unwrap();
        assert_eq!(runtime.focused(), Some(first));
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        assert_eq!(runtime.focused(), Some(second));
    }

    let mut demo = hero_demo(LayoutDirection::LeftToRight);
    demo.kind = CarouselKind::MultiBrowse;
    let mut runtime = Runtime::new(demo).unwrap();
    runtime.render(320., 300., &mut Metrics).unwrap();
    assert!(runtime.dom().by_id("hero-prev").is_none());
    assert!(runtime.dom().by_id("hero-next").is_none());
}

fn interactive(kind: CarouselKind) -> Runtime<Demo> {
    let mut demo = hero_demo(LayoutDirection::LeftToRight);
    demo.kind = kind;
    let mut runtime = Runtime::new(demo).unwrap();
    runtime.render(320., 300., &mut Metrics).unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some("item-0"));
    runtime
}

#[test]
fn tab_skips_disabled_items_in_both_directions_and_leaves_modified_keys_to_the_host() {
    let mut runtime = interactive(CarouselKind::HeroStart);
    for mods in [
        Modifiers {
            control: true,
            ..Modifiers::default()
        },
        Modifiers {
            alt: true,
            ..Modifiers::default()
        },
        Modifiers {
            meta: true,
            ..Modifiers::default()
        },
    ] {
        assert!(!runtime.key(&KeyPress::new(Key::Tab, mods)).unwrap());
        assert_eq!(runtime.focused(), Some("item-0"));
    }
    let backwards = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    assert!(!runtime.key(&KeyPress::new(Key::Tab, backwards)).unwrap());
    assert!(!runtime
        .key(&KeyPress::new(
            Key::Character("q".into()),
            Modifiers::default()
        ))
        .unwrap());
    for (mods, target) in [(Modifiers::default(), "item-2"), (backwards, "item-0")] {
        assert!(runtime.key(&KeyPress::new(Key::Tab, mods)).unwrap());
        runtime.render(320., 300., &mut Metrics).unwrap();
        assert_eq!(runtime.focused(), Some(target));
    }
    assert_eq!(runtime.app().presses, 0);
}

fn wheel(runtime: &mut Runtime<Demo>, delta: (f32, f32), modifiers: Modifiers) -> f32 {
    runtime.render(320., 300., &mut Metrics).unwrap();
    runtime
        .dispatch_scroll_input(ScrollInput {
            position: (80., 55.),
            delta,
            modifiers,
        })
        .unwrap();
    runtime.app().state.offset()
}

#[test]
fn shifted_wheels_translate_the_vertical_axis_only_for_a_plain_shift_chord() {
    let mut runtime = interactive(CarouselKind::HeroStart);
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    for mods in [
        Modifiers::default(),
        Modifiers {
            control: true,
            ..shift
        },
        Modifiers { alt: true, ..shift },
        Modifiers {
            meta: true,
            ..shift
        },
    ] {
        assert_eq!(wheel(&mut runtime, (0., 45.), mods), 0.);
    }
    approximate(wheel(&mut runtime, (0., 45.), shift), 45.);
    approximate(wheel(&mut runtime, (15., 70.), shift), 60.);
    approximate(wheel(&mut runtime, (-30., 0.), Modifiers::default()), 30.);
    assert_eq!(runtime.app().presses, 0);
}

#[test]
fn vertical_wheels_and_focus_moves_stop_at_the_scroll_limits() {
    let mut runtime = interactive(CarouselKind::FullScreen);
    let limits = CarouselLayout::new(runtime.app().config(), &[1.; 6]);
    let plain = Modifiers::default();
    approximate(wheel(&mut runtime, (0., -32.), plain), 0.);
    approximate(wheel(&mut runtime, (0., 32.), plain), 32.);
    approximate(wheel(&mut runtime, (0., -12.), plain), 20.);
    key(&mut runtime, EditKey::End);
    approximate(wheel(&mut runtime, (0., 32.), plain), limits.max_offset());
    key(&mut runtime, EditKey::Up);
    assert_eq!(runtime.focused(), Some("item-4"));
    key(&mut runtime, EditKey::PageUp);
    assert_eq!(runtime.focused(), Some("item-3"));
    key(&mut runtime, EditKey::Down);
    assert_eq!(runtime.focused(), Some("item-4"));
    assert_eq!(runtime.app().presses, 0);
}

#[test]
fn dragging_either_axis_moves_the_track_and_cancel_restores_its_origin() {
    for (kind, x, y) in [
        (CarouselKind::HeroStart, 30., 100.),
        (CarouselKind::FullScreen, 100., 30.),
    ] {
        let mut runtime = interactive(kind);
        runtime
            .dispatch_touch(Event::PointerDown { x: 100., y: 100. })
            .unwrap();
        runtime.dispatch_touch(Event::PointerMove { x, y }).unwrap();
        assert!(runtime.app().state.dragging());
        approximate(runtime.app().state.offset(), 70.);
        runtime.cancel_pointer().unwrap();
        assert!(!runtime.app().state.dragging());
        // Cancellation starts the return animation. Settle it before checking the origin.
        runtime.apply(Message::FinishMotion).unwrap();
        approximate(runtime.app().state.offset(), 0.);
        assert_eq!(runtime.app().presses, 0);
    }
}

struct NavigationDemo(PaginationDemo);

impl Application for NavigationDemo {
    type Message = PaginationMessage;

    fn update(&mut self, message: Self::Message) {
        self.0.update(message);
    }

    fn view(&self) -> View<Self::Message> {
        let mut options = self.0.config();
        options.reduced_motion = true;
        let layout = CarouselLayout::new(options, &[1.; 4]);
        let target = |id: &str, index| FocusNavigation {
            target: id.to_owned(),
            message: PaginationMessage::Item(index),
        };
        let track = Theme::dark().carousel_with_navigation(
            options,
            &layout,
            &self.0.state,
            self.0.items(),
            CarouselNavigationOptions {
                controls: None,
                focus_above: Some(target("above", 10)),
                focus_below: Some(target("below", 11)),
                contrast: DisplayContrast::Increased,
            },
            PaginationMessage::Page,
        );
        let button = |id: &str| {
            View::new(Node::new(Role::Button, id).id(id)).on_press(PaginationMessage::Item(99))
        };
        View::new(Node::new(Role::Window, "Test")).children([
            track,
            button("above"),
            button("below"),
        ])
    }
}

#[test]
fn vertical_navigation_leaves_a_horizontal_track_without_activating_the_target() {
    for (direction, name, message) in [(EditKey::Up, "above", 10), (EditKey::Down, "below", 11)] {
        let demo = pagination_demo(
            CarouselKind::HeroStart,
            LayoutDirection::LeftToRight,
            4,
            Some(1),
        );
        let mut runtime = Runtime::new(NavigationDemo(demo)).unwrap();
        runtime.render(320., 300., &mut Metrics).unwrap();
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        assert_eq!(runtime.focused(), Some("item-0"));
        runtime
            .dispatch(Event::Edit {
                key: direction,
                extend: false,
                by_word: false,
            })
            .unwrap();
        assert_eq!(runtime.focused(), Some(name));
        assert_eq!(runtime.app().0.activations, [message]);
    }
}

#[test]
fn drag_cleanup_keeps_the_last_valid_position_with_nonfinite_events_or_missing_clocks() {
    let layout = CarouselLayout::new(options(CarouselKind::MultiBrowse), &[1.; 6]);
    for invalid in [
        HorizontalDrag::Move {
            delta_x: f32::INFINITY,
        },
        HorizontalDrag::End {
            delta_x: f32::NAN,
            velocity_x: 1000.,
        },
    ] {
        let mut state = CarouselState::default();
        assert!(!state.apply(CarouselInput::HorizontalDrag(invalid), &layout));
        for delta in [0., f32::NAN, f32::NEG_INFINITY] {
            assert!(!state.apply(CarouselInput::Wheel(delta), &layout));
        }
        assert!(state.apply(CarouselInput::GoTo(0), &layout));
        assert!(state.apply(
            CarouselInput::HorizontalDrag(HorizontalDrag::Move { delta_x: -64. }),
            &layout
        ));
        assert!(state.dragging() && state.offset() > 0.);
        assert!(state.apply(CarouselInput::HorizontalDrag(invalid), &layout));
        assert!(!state.advance(None, false, &layout).request_next);
        assert_eq!(state.offset(), 0.);
        assert!(!state.dragging());
        let step = layout.item_offset(1).unwrap();
        state.apply(CarouselInput::Wheel(step * 0.8), &layout);
        assert!(!state.advance(Some(f64::NAN), false, &layout).request_next);
        assert_eq!(state.offset(), step);
    }
}

#[test]
fn replacing_the_carousel_during_a_wheel_or_fling_keeps_the_new_layout_in_bounds() {
    let opts = options(CarouselKind::HeroStart);
    let full = CarouselLayout::new(opts, &[1.; 8]);
    let empty = CarouselLayout::new(opts, &[]);
    for start in [CarouselInput::Wheel(180.), CarouselInput::GoTo(6)] {
        let mut state = CarouselState::default();
        assert!(state.apply(start, &full));
        assert!(!state.advance(None, false, &empty).request_next);
        assert_eq!(state.active_index(&empty), None);
        assert_eq!(state.offset(), 0.);
        state.apply(
            CarouselInput::HorizontalDrag(HorizontalDrag::End {
                delta_x: -60.,
                velocity_x: 700.,
            }),
            &empty,
        );
        assert_eq!(state.target_index(&empty), None);
        assert_eq!(state.offset(), 0.);
    }
    let free = CarouselLayout::new(options(CarouselKind::Uncontained), &[1.; 6]);
    for velocity in [0., f32::NAN, f32::INFINITY] {
        let mut state = CarouselState::default();
        state.apply(
            CarouselInput::HorizontalDrag(HorizontalDrag::End {
                delta_x: -40.,
                velocity_x: velocity,
            }),
            &free,
        );
        assert!(!state.advance(Some(20.), false, &free).request_next);
        assert_eq!(state.offset(), 40.);
        assert!(!state.advance(Some(40.), false, &empty).request_next);
        assert_eq!(state.offset(), 0.);
    }
}

#[test]
fn paging_to_a_disabled_edge_uses_the_last_enabled_item_in_that_direction() {
    for (edge, start, expected, key) in [
        (3, "item-1", "item-2", EditKey::PageDown),
        (0, "item-2", "item-1", EditKey::PageUp),
    ] {
        let mut demo = pagination_demo(
            CarouselKind::MultiBrowse,
            LayoutDirection::LeftToRight,
            4,
            Some(edge),
        );
        demo.viewport_width = 960.;
        let layout = CarouselLayout::for_items(demo.config(), &demo.items());
        assert_eq!(layout.item_count(), 4);
        assert_eq!(layout.slots(0.).len(), 4);
        let mut rt = Runtime::new(demo).unwrap();
        rt.render(960., 220., &mut Metrics).unwrap();
        rt.queue().focus(start);
        rt.render(960., 220., &mut Metrics).unwrap();
        assert_eq!(rt.focused(), Some(start));
        rt.dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false,
        })
        .unwrap();
        rt.render(960., 220., &mut Metrics).unwrap();
        assert_eq!(rt.focused(), Some(expected));
        assert!(rt.app().activations.is_empty());
    }
}
