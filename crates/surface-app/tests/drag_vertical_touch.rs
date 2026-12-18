use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, HorizontalDrag, HorizontalDragSession, Runtime, View};

#[derive(Clone)]
enum Msg {
    Drag(HorizontalDrag),
    Tap,
    Replace,
    Relocate,
    Change(Binding),
}

#[derive(Clone, Copy, Debug, Default)]
enum Binding {
    #[default]
    Original,
    WrongSession,
    SelfTarget,
    Missing,
    DifferentRole,
    WheelOwner,
    ChildDisabled,
    ChildUnclipped,
    OtherTarget,
    ShortContent,
}
struct App {
    session: HorizontalDragSession,
    events: Vec<HorizontalDrag>,
    taps: usize,
    relocated: bool,
    binding: Binding,
}
impl Application for App {
    type Message = Msg;
    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Drag(e) => self.events.push(e),
            Msg::Tap => self.taps += 1,
            Msg::Replace => self.session = HorizontalDragSession::new(),
            Msg::Relocate => self.relocated = true,
            Msg::Change(binding) => self.binding = binding,
        }
    }
    fn view(&self) -> View<Msg> {
        let content_height = if matches!(self.binding, Binding::ShortContent) {
            60.
        } else {
            300.
        };
        let button = View::new(
            Node::new(Role::Button, "Tap")
                .id("button")
                .styled(Style::column().height(Length::Px(content_height))),
        )
        .on_press(Msg::Tap);
        let mut button = Some(button);
        let child = View::new(
            Node::new(Role::Group, "")
                .id("content")
                .disabled(matches!(self.binding, Binding::ChildDisabled))
                .styled(
                    Style::column()
                        .width(Length::Px(180.))
                        .height(Length::Px(100.))
                        .clip(!matches!(self.binding, Binding::ChildUnclipped)),
                ),
        )
        .children(if self.relocated {
            vec![View::new(
                Node::new(Role::Group, "").styled(Style::column().height(Length::Px(300.))),
            )]
        } else {
            vec![button.take().unwrap()]
        });
        let child = if matches!(self.binding, Binding::WheelOwner) {
            child.on_vertical_scroll(|scroll| {
                Some(surface_app::VerticalScrollResponse {
                    consumed: scroll.delta,
                    message: Msg::Tap,
                })
            })
        } else {
            child
        };
        let target = match self.binding {
            Binding::SelfTarget => "panel",
            Binding::Missing => "missing",
            Binding::OtherTarget => "button",
            _ => "content",
        };
        let session = if matches!(self.binding, Binding::WrongSession) {
            HorizontalDragSession::new()
        } else {
            self.session.clone()
        };
        let role = if matches!(self.binding, Binding::DifferentRole) {
            Role::Main
        } else {
            Role::Group
        };
        View::new(
            Node::new(role, "").id("panel").styled(
                Style::column()
                    .width(Length::Px(180.))
                    .height(Length::Px(100.)),
            ),
        )
        .children(if self.relocated {
            vec![child, button.take().unwrap()]
        } else {
            vec![child]
        })
        .horizontal_drag_vertical_touch(session, target)
        .on_horizontal_drag(self.session.clone(), Msg::Drag)
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size, size)
    }
}
fn draw(rt: &mut Runtime<App>) {
    rt.render(200., 120., &mut Metrics).unwrap();
}
fn new() -> Runtime<App> {
    let mut rt = Runtime::new(App {
        session: HorizontalDragSession::new(),
        events: vec![],
        taps: 0,
        relocated: false,
        binding: Binding::Original,
    })
    .unwrap();
    draw(&mut rt);
    rt
}
fn touch(rt: &mut Runtime<App>, e: Event) {
    rt.dispatch_touch(e).unwrap();
}
fn down(rt: &mut Runtime<App>) {
    touch(rt, Event::PointerDown { x: 40., y: 80. });
}
fn mv(rt: &mut Runtime<App>, x: f32, y: f32) {
    touch(rt, Event::PointerMove { x, y });
}
fn up(rt: &mut Runtime<App>, x: f32, y: f32) {
    touch(rt, Event::PointerUp { x, y });
}
fn offset(rt: &Runtime<App>) -> f32 {
    rt.scroll_metrics("content").unwrap().offset.1
}
#[test]
fn vertical_pan_release_and_cancel_keep_drag_and_tap_idle() {
    let mut rt = new();
    down(&mut rt);
    assert!(rt.has_touch_scroll_capture());
    mv(&mut rt, 41., 40.);
    draw(&mut rt);
    assert_eq!(offset(&rt), 40.);
    up(&mut rt, 41., 30.);
    draw(&mut rt);
    assert_eq!(offset(&rt), 50.);
    assert!(rt.app().events.is_empty());
    assert_eq!(rt.app().taps, 0);
    down(&mut rt);
    mv(&mut rt, 40., 20.);
    draw(&mut rt);
    assert_eq!(offset(&rt), 110.);
    rt.cancel_pointer().unwrap();
    draw(&mut rt);
    assert_eq!(offset(&rt), 50.);
    assert!(rt.app().events.is_empty());
}
#[test]
fn horizontal_release_and_tap_keep_existing_behavior() {
    let mut rt = new();
    down(&mut rt);
    up(&mut rt, 80., 81.);
    assert!(matches!(
        rt.app().events.as_slice(),
        [HorizontalDrag::End { delta_x: 40., .. }]
    ));
    assert_eq!(rt.app().taps, 0);
    draw(&mut rt);
    down(&mut rt);
    up(&mut rt, 40., 80.);
    assert_eq!(rt.app().taps, 1);
}
#[test]
fn replacement_session_stops_contact_without_stale_callback() {
    let mut rt = new();
    down(&mut rt);
    mv(&mut rt, 40., 40.);
    draw(&mut rt);
    rt.apply(Msg::Replace).unwrap();
    draw(&mut rt);
    up(&mut rt, 40., 20.);
    assert!(rt.app().events.is_empty());
    assert_eq!(rt.app().taps, 0);
}
#[test]
fn horizontal_move_keeps_drag_and_vertical_scroll_clamps() {
    let mut rt = new();
    down(&mut rt);
    mv(&mut rt, 80., 81.);
    up(&mut rt, 90., 81.);
    assert!(matches!(
        rt.app().events.as_slice(),
        [
            HorizontalDrag::Move { delta_x: 40. },
            HorizontalDrag::End { delta_x: 50., .. }
        ]
    ));
    draw(&mut rt);
    down(&mut rt);
    mv(&mut rt, 40., -1000.);
    draw(&mut rt);
    assert_eq!(offset(&rt), 200.);
    up(&mut rt, 40., -1000.);
    draw(&mut rt);
    assert_eq!(offset(&rt), 200.);
    assert_eq!(rt.app().taps, 0);
}
#[test]
fn tied_motion_retires_both_candidates() {
    let mut rt = new();
    down(&mut rt);
    mv(&mut rt, 60., 100.);
    up(&mut rt, 40., 80.);
    assert!(rt.app().events.is_empty());
    assert_eq!(rt.app().taps, 0);
    draw(&mut rt);
    down(&mut rt);
    up(&mut rt, 40., 80.);
    assert_eq!(rt.app().taps, 1);
}

#[test]
fn moved_hit_does_not_keep_scrolling_previous_child() {
    let mut rt = new();
    down(&mut rt);
    mv(&mut rt, 40., 40.);
    draw(&mut rt);
    assert_eq!(offset(&rt), 40.);
    rt.apply(Msg::Relocate).unwrap();
    draw(&mut rt);
    mv(&mut rt, 40., 20.);
    up(&mut rt, 40., 20.);
    draw(&mut rt);
    assert_eq!(offset(&rt), 40.);
    assert!(rt.app().events.is_empty());
    assert_eq!(rt.app().taps, 0);
}

#[test]
fn an_unusable_scroll_target_leaves_the_horizontal_drag_available() {
    for binding in [
        Binding::WrongSession,
        Binding::SelfTarget,
        Binding::Missing,
        Binding::WheelOwner,
        Binding::ChildDisabled,
        Binding::ChildUnclipped,
        Binding::ShortContent,
    ] {
        let mut rt = new();
        rt.apply(Msg::Change(binding)).unwrap();
        draw(&mut rt);
        down(&mut rt);
        assert!(!rt.has_touch_scroll_capture(), "{binding:?}");
        up(&mut rt, 110., 80.);
        assert!(
            matches!(
                rt.app().events.as_slice(),
                [HorizontalDrag::End { delta_x: 70., .. }]
            ),
            "{binding:?}"
        );
        assert_eq!(rt.app().taps, 0);
    }
}

#[test]
fn changing_the_drag_binding_or_child_during_a_pan_cannot_finish_as_a_tap() {
    for binding in [
        Binding::OtherTarget,
        Binding::DifferentRole,
        Binding::WheelOwner,
        Binding::ChildDisabled,
        Binding::ChildUnclipped,
    ] {
        let mut rt = new();
        down(&mut rt);
        mv(&mut rt, 40., 60.);
        draw(&mut rt);
        assert_eq!(offset(&rt), 20.);
        rt.apply(Msg::Change(binding)).unwrap();
        draw(&mut rt);
        let after = rt.scroll_metrics("content");
        mv(&mut rt, 40., 20.);
        up(&mut rt, 40., 10.);
        draw(&mut rt);
        assert_eq!(rt.scroll_metrics("content"), after, "{binding:?}");
        assert_eq!(rt.app().taps, 0, "{binding:?}");
        assert!(rt.app().events.is_empty(), "{binding:?}");
        assert!(!rt.has_touch_scroll_capture());
    }
}
