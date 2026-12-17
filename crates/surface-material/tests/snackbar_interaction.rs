//! Pause on hover, focus and touch hold, and swipe to dismiss.

use std::time::Duration;

use surface::{ExtendedPaintOp, Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    AnimationFrame, Application, Event, FrameInput, FramePress, HorizontalDrag,
    InputAnimationUpdate, Runtime, View,
};
use surface_material::{
    snackbar_is_held, SnackbarDuration, SnackbarId, SnackbarQueue, SnackbarSwipe, Theme,
};

const ID: &str = "notice";
const WIDTH: f32 = 400.;

#[derive(Clone, Copy)]
enum Message {
    Undo,
    Close,
    Drag(HorizontalDrag, f32),
}

struct App {
    queue: SnackbarQueue<&'static str>,
    first: SnackbarId,
    swipe: SnackbarSwipe,
    now: Duration,
    closed: usize,
    expired: usize,
    undid: usize,
}

impl App {
    fn new() -> Self {
        let mut queue = SnackbarQueue::default();
        let first = queue
            .push("Saved", SnackbarDuration::Short, false, Duration::ZERO)
            .unwrap();
        Self {
            queue,
            first,
            swipe: SnackbarSwipe::new(),
            now: Duration::ZERO,
            closed: 0,
            expired: 0,
            undid: 0,
        }
    }

    fn close(&mut self) {
        if self.queue.dismiss(self.first, self.now).is_some() {
            self.closed += 1;
        }
    }
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Undo => self.undid += 1,
            Message::Close => self.close(),
            Message::Drag(drag, width) => {
                if self.swipe.apply(drag, width) {
                    self.close();
                }
            }
        }
    }

    fn observes_frame_input(&self) -> bool {
        true
    }

    fn animation_frame_with_press_detail(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        _: Option<&str>,
        _: Option<FramePress<'_>>,
        _: Option<&str>,
    ) -> InputAnimationUpdate {
        if let Some(ms) = frame.now_ms {
            self.now = Duration::from_secs_f64(ms / 1000.);
        }
        let held = snackbar_is_held(&frame, &input, ID);
        let mut changed = false;
        if let Some((id, _)) = self.queue.current() {
            self.queue.set_paused(id, held, self.now);
        }
        if self.queue.expire(self.now).is_some() {
            self.expired += 1;
            changed = true;
        }
        InputAnimationUpdate {
            animation: surface_app::AnimationUpdate {
                rebuild: changed,
                request_next: false,
            },
            ..InputAnimationUpdate::default()
        }
    }

    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let notice = self.queue.current().map(|_| {
            let view = theme.snackbar(
                ID,
                "Saved",
                Some(("Undo", Message::Undo)),
                Some(("Dismiss notice", Message::Close)),
            );
            self.swipe
                .attach(view, |drag, width| Message::Drag(drag, width))
        });
        View::new(
            Node::new(Role::Window, "Test").styled(Style::column().width(Length::Percent(1.))),
        )
        .children(
            [theme.button("open", "Other", Message::Undo)]
                .into_iter()
                .chain(notice),
        )
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}

fn draw(rt: &mut Runtime<App>) {
    rt.render_extended(WIDTH, 300., &mut Metrics).unwrap();
}

fn at(rt: &mut Runtime<App>, ms: f64) {
    rt.set_time(ms);
    draw(rt);
}

fn start() -> Runtime<App> {
    let mut rt = Runtime::new(App::new()).unwrap();
    at(&mut rt, 0.);
    rt
}

fn panel(rt: &Runtime<App>) -> Rect {
    rt.computed().unwrap().nodes[rt.dom().by_id(ID).unwrap().index()].bounds
}

/// A point on the message text, away from both controls.
fn inside(rt: &Runtime<App>) -> (f32, f32) {
    let bounds = panel(rt);
    (bounds.x + 20., bounds.y + bounds.height / 2.)
}

fn shown(rt: &Runtime<App>) -> bool {
    rt.app().queue.current().is_some()
}

fn tab_to(rt: &mut Runtime<App>, id: &str) {
    for _ in 0..3 {
        if rt.focused() == Some(id) {
            break;
        }
        rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
    }
    assert_eq!(rt.focused(), Some(id));
}

fn pointer_move(rt: &mut Runtime<App>, (x, y): (f32, f32)) {
    rt.dispatch(Event::PointerMove { x, y }).unwrap();
}

#[test]
fn hover_over_the_passive_panel_pauses_and_leaving_resumes_the_remaining_time() {
    let mut rt = start();
    let point = inside(&rt);
    rt.set_time(1000.);
    pointer_move(&mut rt, point);
    draw(&mut rt);
    at(&mut rt, 60_000.);
    assert!(shown(&rt));
    assert!(rt.app().queue.is_paused());
    assert_eq!(rt.app().queue.deadline(), None);

    rt.dispatch(Event::PointerLeave).unwrap();
    draw(&mut rt);
    assert_eq!(rt.app().queue.deadline(), Some(Duration::from_secs(63)));
    at(&mut rt, 62_999.);
    assert!(shown(&rt));
    at(&mut rt, 63_000.);
    assert!(!shown(&rt));
    assert_eq!(rt.app().expired, 1);
}

#[test]
fn focus_on_a_control_pauses_and_moving_focus_away_resumes() {
    let mut rt = start();
    rt.set_time(1000.);
    tab_to(&mut rt, &format!("{ID}-dismiss"));
    draw(&mut rt);
    at(&mut rt, 20_000.);
    assert!(shown(&rt));
    assert!(rt.app().queue.is_paused());

    tab_to(&mut rt, "open");
    draw(&mut rt);
    at(&mut rt, 22_999.);
    assert!(shown(&rt));
    at(&mut rt, 23_000.);
    assert!(!shown(&rt));
}

#[test]
fn a_held_touch_pauses_until_release() {
    let mut rt = start();
    let (x, y) = inside(&rt);
    rt.set_time(1000.);
    rt.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    draw(&mut rt);
    at(&mut rt, 20_000.);
    assert!(shown(&rt));
    rt.dispatch_touch(Event::PointerUp { x, y }).unwrap();
    draw(&mut rt);
    at(&mut rt, 22_999.);
    assert!(shown(&rt));
    at(&mut rt, 23_000.);
    assert!(!shown(&rt));
}

#[test]
fn a_swipe_past_half_the_width_dismisses_like_close_in_either_direction() {
    for (sign, use_touch) in [(1., false), (-1., false), (1., true), (-1., true)] {
        let mut rt = start();
        let width = panel(&rt).width;
        let (x, y) = (panel(&rt).x + width / 2., inside(&rt).1);
        let end = x + sign * (width * 0.5 + 10.);
        let send = |rt: &mut Runtime<App>, event| {
            if use_touch {
                rt.dispatch_touch(event).unwrap();
            } else {
                rt.dispatch(event).unwrap();
            }
        };
        rt.set_time(100.);
        send(&mut rt, Event::PointerDown { x, y });
        rt.set_time(1100.);
        send(&mut rt, Event::PointerMove { x: end, y });
        draw(&mut rt);
        assert!(shown(&rt), "a move alone does not dismiss");
        assert_eq!(rt.app().swipe.offset(), end - x);
        rt.set_time(2100.);
        send(&mut rt, Event::PointerUp { x: end, y });
        draw(&mut rt);
        assert!(!shown(&rt), "sign {sign}, touch {use_touch}");
        assert_eq!((rt.app().closed, rt.app().expired), (1, 0));
    }
}

#[test]
fn a_short_slow_or_cancelled_swipe_returns_the_panel() {
    let mut swipe = SnackbarSwipe::new();
    assert!(!swipe.apply(HorizontalDrag::Move { delta_x: 40. }, 300.));
    assert_eq!(swipe.offset(), 40.);
    assert!(!swipe.apply(
        HorizontalDrag::End {
            delta_x: 149.,
            velocity_x: 399.,
        },
        300.,
    ));
    assert_eq!(swipe.offset(), 0.);
    // A fling back toward the start does not dismiss.
    assert!(!swipe.apply(
        HorizontalDrag::End {
            delta_x: 40.,
            velocity_x: -900.,
        },
        300.,
    ));
    swipe.apply(HorizontalDrag::Move { delta_x: -90. }, 300.);
    assert!(!swipe.apply(HorizontalDrag::Cancel, 300.));
    assert_eq!(swipe.offset(), 0.);
    for delta_x in [f32::NAN, f32::INFINITY] {
        assert!(!swipe.apply(HorizontalDrag::Move { delta_x }, 300.));
        assert_eq!(swipe.offset(), 0.);
    }
    assert!(!swipe.apply(
        HorizontalDrag::End {
            delta_x: 200.,
            velocity_x: 0.,
        },
        0.,
    ));
}

#[test]
fn a_short_fling_dismisses_and_keeps_its_offset_for_the_exit() {
    let mut swipe = SnackbarSwipe::new();
    assert!(swipe.apply(
        HorizontalDrag::End {
            delta_x: -40.,
            velocity_x: -400.,
        },
        300.,
    ));
    assert_eq!(swipe.offset(), -40.);
}

#[test]
fn a_tap_on_a_control_still_activates_it() {
    let mut rt = start();
    let id = rt.dom().by_id(&format!("{ID}-action")).unwrap();
    let bounds = rt.computed().unwrap().nodes[id.index()].bounds;
    let (x, y) = (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.);
    rt.dispatch(Event::PointerDown { x, y }).unwrap();
    rt.dispatch(Event::PointerUp { x: x + 2., y }).unwrap();
    assert_eq!(rt.app().undid, 1);
    assert!(shown(&rt));
}

#[test]
fn pause_applies_only_to_the_visible_timed_item() {
    let secs = Duration::from_secs;
    let mut queue = SnackbarQueue::default();
    let first = queue
        .push("first", SnackbarDuration::Short, false, secs(0))
        .unwrap();
    let action = queue
        .push("undo", SnackbarDuration::Short, true, secs(0))
        .unwrap();
    assert!(!queue.set_paused(action, true, secs(1)), "not visible");
    assert!(!queue.set_paused(first, false, secs(1)), "not paused");
    assert!(queue.set_paused(first, true, secs(1)));
    assert!(!queue.set_paused(first, true, secs(2)), "already paused");
    assert_eq!(queue.expire(secs(30)), None);
    // A longer reading time also applies to a paused item.
    assert!(!queue.extend_timeout(first, secs(2), secs(30)));
    assert!(queue.extend_timeout(first, secs(8), secs(30)));
    assert!(queue.set_paused(first, false, secs(30)));
    assert_eq!(queue.deadline(), Some(secs(38)));
    assert!(!queue.set_paused(first, true, secs(38)), "already due");
    assert!(!queue.set_paused(first, true, secs(31)), "older time");
    assert_eq!(queue.dismiss(first, secs(38)), Some("first"));
    assert!(!queue.is_paused());
    assert!(!queue.set_paused(action, true, secs(39)), "no timeout");
}

#[test]
fn the_painted_panel_follows_the_drag_without_moving_its_layout() {
    let mut rt = start();
    let before = panel(&rt);
    let (x, y) = inside(&rt);
    rt.dispatch(Event::PointerDown { x, y }).unwrap();
    rt.dispatch(Event::PointerMove { x: x + 60., y }).unwrap();
    let list = rt.render_extended(WIDTH, 300., &mut Metrics).unwrap();
    let shift = list.ops().iter().find_map(|op| match op {
        ExtendedPaintOp::BeginTransformGroup { transform } => {
            Some(transform.destination.x - transform.source.x)
        }
        _ => None,
    });
    assert_eq!(shift, Some(60.));
    assert_eq!(panel(&rt), before);
    rt.dispatch(Event::PointerUp { x: x + 60., y }).unwrap();
    let list = rt.render_extended(WIDTH, 300., &mut Metrics).unwrap();
    assert!(!list
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::BeginTransformGroup { .. })));
}
