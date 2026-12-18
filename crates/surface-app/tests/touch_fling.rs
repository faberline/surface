use surface::{ExtendedPaintOp, Length, Node, PaintTransform, Rect, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, View};

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size, size)
    }
}

#[derive(Clone)]
enum Message {}

// Eight rows of 48 px in a 120 px viewport: the limit is 264 px.
struct List;
impl Application for List {
    type Message = Message;
    fn update(&mut self, _: Message) {}
    fn view(&self) -> View<Message> {
        let rows = View::new(Node::new(Role::Group, "").styled(Style::column())).children(
            (0..8).map(|index| {
                View::new(
                    Node::new(Role::Group, "Row")
                        .id(format!("row-{index}"))
                        .styled(
                            Style::column()
                                .width(Length::Px(200.))
                                .height(Length::Px(48.)),
                        ),
                )
            }),
        );
        let viewport = View::new(
            Node::new(Role::Group, "List").id("list").styled(
                Style::column()
                    .width(Length::Px(200.))
                    .height(Length::Px(120.))
                    .clip(true),
            ),
        )
        .children([rows])
        .vertical_touch_scroll();
        View::new(Node::new(Role::Window, "Window").styled(Style::column().padding(10.)))
            .children([viewport])
    }
}

const X: f32 = 60.;
const Y: f32 = 100.;

fn runtime() -> Runtime<List> {
    let mut rt = Runtime::new(List).unwrap();
    rt.set_time(0.);
    rt.render(320., 300., &mut Metrics).unwrap();
    rt
}

fn draw(rt: &mut Runtime<List>, now: f64) {
    rt.set_time(now);
    rt.render(320., 300., &mut Metrics).unwrap();
}

fn offset(rt: &Runtime<List>) -> f32 {
    rt.scroll_metrics("list").unwrap().offset.1
}

/// Swipe up by `step` px every 10 ms, `count` times, then release at the
/// time of the last move plus `hold` ms. Returns the release time.
fn swipe(rt: &mut Runtime<List>, step: f32, count: usize, hold: f64) -> f64 {
    rt.set_time(0.);
    rt.dispatch_touch(Event::PointerDown { x: X, y: Y })
        .unwrap();
    let mut y = Y;
    let mut now = 0.;
    for _ in 0..count {
        y -= step;
        now += 10.;
        rt.set_time(now);
        rt.dispatch_touch(Event::PointerMove { x: X, y }).unwrap();
    }
    now += hold;
    rt.set_time(now);
    rt.dispatch_touch(Event::PointerUp { x: X, y }).unwrap();
    now
}

#[test]
fn release_with_speed_continues_and_decays_on_the_controlled_clock() {
    let mut rt = runtime();
    // 5 px per 10 ms is 500 px/s. Eight steps pan 40 px.
    let release = swipe(&mut rt, 5., 8, 0.);
    draw(&mut rt, release);
    assert_eq!(offset(&rt), 40.);
    assert!(rt.needs_frame());
    // distance(t) = 500 * 0.35 * (1 - exp(-t / 0.35))
    draw(&mut rt, release + 100.);
    let expected = 40. + 175. * (1. - (-0.1f32 / 0.35).exp());
    assert!((offset(&rt) - expected).abs() < 1., "{}", offset(&rt));
    let mut last = offset(&rt);
    for step in 2..=10 {
        draw(&mut rt, release + 100. * step as f64);
        assert!(offset(&rt) >= last);
        last = offset(&rt);
    }
    draw(&mut rt, release + 10_000.);
    assert!((offset(&rt) - 215.).abs() < 1.5, "{}", offset(&rt));
    draw(&mut rt, release + 10_100.);
    assert!(!rt.needs_frame());
}

#[test]
fn fling_result_does_not_depend_on_the_frame_rate() {
    let mut a = runtime();
    let mut b = runtime();
    let release = swipe(&mut a, 5., 8, 0.);
    swipe(&mut b, 5., 8, 0.);
    draw(&mut a, release + 400.);
    for i in 1..=40 {
        draw(&mut b, release + 10. * i as f64);
    }
    assert!((offset(&a) - offset(&b)).abs() < 0.01);
}

#[test]
fn slow_release_and_missing_clock_do_not_fling() {
    let mut rt = runtime();
    // The finger rests for 300 ms before it lifts.
    let release = swipe(&mut rt, 5., 8, 300.);
    draw(&mut rt, release + 200.);
    assert_eq!(offset(&rt), 40.);
    assert!(!rt.needs_frame());

    let mut rt = Runtime::new(List).unwrap();
    rt.render(320., 300., &mut Metrics).unwrap();
    rt.dispatch_touch(Event::PointerDown { x: X, y: Y })
        .unwrap();
    let mut y = Y;
    for _ in 0..8 {
        y -= 5.;
        rt.dispatch_touch(Event::PointerMove { x: X, y }).unwrap();
    }
    rt.dispatch_touch(Event::PointerUp { x: X, y }).unwrap();
    rt.render(320., 300., &mut Metrics).unwrap();
    assert_eq!(offset(&rt), 40.);
    assert!(!rt.needs_frame());
}

#[test]
fn a_new_touch_stops_the_fling() {
    let mut rt = runtime();
    let release = swipe(&mut rt, 5., 8, 0.);
    draw(&mut rt, release + 100.);
    let stopped = offset(&rt);
    assert!(stopped > 40.);
    rt.set_time(release + 100.);
    rt.dispatch_touch(Event::PointerDown { x: X, y: Y })
        .unwrap();
    assert!(!rt.needs_frame());
    draw(&mut rt, release + 1_000.);
    assert_eq!(offset(&rt), stopped);
}

#[test]
fn wheel_and_trackpad_scrolling_do_not_fling() {
    let mut rt = runtime();
    for now in [10., 20., 30.] {
        rt.set_time(now);
        rt.dispatch(Event::Scroll {
            x: X,
            y: Y,
            delta_x: 0.,
            delta_y: 20.,
        })
        .unwrap();
    }
    rt.set_time(40.);
    rt.render(320., 300., &mut Metrics).unwrap();
    assert_eq!(offset(&rt), 60.);
    draw(&mut rt, 2_000.);
    assert_eq!(offset(&rt), 60.);
    // Scrollbar fade may need frames; no fling or overscroll moves anything.
    rt.dispatch(Event::Scroll {
        x: X,
        y: Y,
        delta_x: 0.,
        delta_y: 5_000.,
    })
    .unwrap();
    let list = rt.render_extended(320., 300., &mut Metrics).unwrap();
    assert_eq!(offset(&rt), 264.);
    assert!(!list
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::BeginTransformGroup { .. })));
}

fn stretch(rt: &mut Runtime<List>, now: f64) -> Option<PaintTransform> {
    rt.set_time(now);
    let list = rt.render_extended(320., 300., &mut Metrics).unwrap();
    list.ops().iter().find_map(|op| match op {
        ExtendedPaintOp::BeginTransformGroup { transform } => Some(*transform),
        _ => None,
    })
}

fn list_bounds(rt: &Runtime<List>) -> Rect {
    let id = rt.dom().by_id("list").unwrap();
    rt.computed().unwrap().nodes[id.index()].bounds
}

#[test]
fn pulling_past_the_end_stretches_and_release_settles() {
    let mut rt = runtime();
    rt.set_time(0.);
    rt.dispatch_touch(Event::PointerDown { x: X, y: Y })
        .unwrap();
    // 280 px is 16 px past the limit of 264: stretch = 0.5 * 16 / 120.
    rt.set_time(10.);
    rt.dispatch_touch(Event::PointerMove { x: X, y: Y - 280. })
        .unwrap();
    let held = stretch(&mut rt, 20.).expect("held stretch");
    let bounds = list_bounds(&rt);
    let fraction = 0.5 * 16. / 120.;
    assert_eq!(offset(&rt), 264.);
    assert!((held.destination.height - bounds.height * (1. + fraction)).abs() < 0.01);
    assert_eq!(held.destination.y, bounds.y);
    assert_eq!(held.clip, bounds);
    assert_eq!(held.source, bounds);
    assert!(!rt.needs_frame());
    // Hold keeps the stretch while the finger stays down.
    assert!(stretch(&mut rt, 5_000.).is_some());

    rt.set_time(5_000.);
    rt.dispatch_touch(Event::PointerUp { x: X, y: Y - 280. })
        .unwrap();
    assert!(rt.needs_frame());
    let half = stretch(&mut rt, 5_150.).expect("settling");
    assert!(half.destination.height < held.destination.height);
    assert!(half.destination.height > bounds.height);
    assert!(stretch(&mut rt, 5_300.).is_none());
    assert!(!rt.needs_frame());
}

#[test]
fn top_end_anchors_the_stretch_at_the_bottom_and_reduced_motion_turns_it_off() {
    let mut rt = runtime();
    rt.set_time(0.);
    rt.dispatch_touch(Event::PointerDown { x: X, y: Y })
        .unwrap();
    rt.set_time(10.);
    // Pull down at offset 0.
    rt.dispatch_touch(Event::PointerMove { x: X, y: Y + 40. })
        .unwrap();
    let t = stretch(&mut rt, 20.).expect("top stretch");
    let b = list_bounds(&rt);
    assert!(t.destination.height > b.height);
    assert!((t.destination.y + t.destination.height - (b.y + b.height)).abs() < 0.01);
    assert_eq!(offset(&rt), 0.);

    rt.set_reduced_motion(true);
    assert!(stretch(&mut rt, 30.).is_none());
    assert_eq!(offset(&rt), 0.);
}

#[test]
fn a_fling_that_reaches_the_end_clamps_and_shows_a_settling_stretch() {
    let mut rt = runtime();
    // 40 px per 10 ms is 4000 px/s: far more than the 264 px limit.
    let release = swipe(&mut rt, 20., 4, 0.);
    let mut seen = false;
    let mut now = release;
    for _ in 0..40 {
        now += 16.;
        seen |= stretch(&mut rt, now).is_some();
        assert!(offset(&rt) <= 264.);
    }
    assert_eq!(offset(&rt), 264.);
    assert!(seen, "the fling shows a stretch at the end");
    assert!(stretch(&mut rt, now + 2_000.).is_none());
    assert!(!rt.needs_frame());
}
