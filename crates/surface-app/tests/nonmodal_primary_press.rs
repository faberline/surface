use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{AnimationFrame, Application, Event, Runtime, View};

#[derive(Clone)]
enum Message {
    Press,
    Dismiss,
}

#[derive(Default)]
struct ObservingApp {
    popup: bool,
    modal: bool,
    presses: usize,
    points: Vec<(f32, f32)>,
    observed_popup_in_frame: Vec<bool>,
}
impl Application for ObservingApp {
    type Message = Message;
    fn update(&mut self, message: Message) {
        match message {
            Message::Press => self.presses += 1,
            Message::Dismiss => self.modal = false,
        }
    }
    fn nonmodal_primary_press(&mut self, frame: AnimationFrame<'_>, position: (f32, f32)) -> bool {
        assert!(frame.layout.is_some());
        self.points.push(position);
        self.observed_popup_in_frame
            .push(frame.dom.by_id("popup").is_some());
        let changed = self.popup;
        self.popup = false;
        changed
    }
    fn view(&self) -> View<Message> {
        let button = View::new(
            Node::new(Role::Button, "Run").id("button").styled(
                Style::column()
                    .width(Length::Px(60.))
                    .height(Length::Px(40.)),
            ),
        )
        .on_press(Message::Press)
        .accessible_activation();
        let mut children = vec![button];
        if self.popup {
            children.push(View::new(
                Node::new(Role::Group, "Popup").id("popup").styled(
                    Style::column()
                        .width(Length::Px(40.))
                        .height(Length::Px(20.)),
                ),
            ));
        }
        if self.modal {
            children.push(
                View::new(
                    Node::new(Role::Dialog, "Modal").id("modal").styled(
                        Style::column()
                            .width(Length::Px(80.))
                            .height(Length::Px(40.)),
                    ),
                )
                .modal(Message::Dismiss),
            );
        }
        View::new(
            Node::new(Role::Window, "Test").styled(
                Style::column()
                    .width(Length::Px(200.))
                    .height(Length::Px(200.)),
            ),
        )
        .children(children)
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}
fn render(runtime: &mut Runtime<ObservingApp>) {
    runtime.render(200., 200., &mut Metrics).unwrap();
}
fn fixture(modal: bool) -> Runtime<ObservingApp> {
    let mut runtime = Runtime::new(ObservingApp {
        popup: true,
        modal,
        ..Default::default()
    })
    .unwrap();
    render(&mut runtime);
    runtime
}
fn down(x: f32, y: f32) -> Event {
    Event::PointerDown { x, y }
}
fn up(x: f32, y: f32) -> Event {
    Event::PointerUp { x, y }
}

#[test]
fn blank_mouse_and_touch_are_observed_synchronously_without_a_frame_between_events() {
    for touch in [false, true] {
        let mut runtime = fixture(false);
        if touch {
            runtime.dispatch_touch(down(160., 160.)).unwrap();
            runtime.dispatch_touch(up(160., 160.)).unwrap();
        } else {
            runtime.dispatch(down(160., 160.)).unwrap();
            runtime.dispatch(up(160., 160.)).unwrap();
        }
        assert_eq!(runtime.app().points, [(160., 160.)]);
        assert_eq!(runtime.app().observed_popup_in_frame, [true]);
        assert_eq!(runtime.app().presses, 0);
        render(&mut runtime);
        assert!(runtime.dom().by_id("popup").is_none());
    }
}

#[test]
fn pointer_and_keyboard_actions_are_not_consumed_or_duplicated() {
    let mut runtime = fixture(false);
    runtime.dispatch(down(20., 20.)).unwrap();
    runtime.dispatch(up(20., 20.)).unwrap();
    assert_eq!(runtime.app().points, [(20., 20.)]);
    assert_eq!(runtime.app().presses, 1);
    render(&mut runtime);
    assert!(runtime.dom().by_id("popup").is_none());
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some("button"));
    runtime.dispatch(Event::Activate).unwrap();
    assert_eq!(runtime.app().presses, 2);
    assert_eq!(runtime.app().points.len(), 1);
}

#[test]
fn missing_layout_and_nonfinite_down_do_not_invoke_the_observer() {
    let mut runtime = Runtime::new(ObservingApp {
        popup: true,
        ..Default::default()
    })
    .unwrap();
    runtime.dispatch(down(20., 20.)).unwrap();
    assert!(runtime.app().points.is_empty());
    render(&mut runtime);
    runtime.dispatch(down(f32::NAN, 20.)).unwrap();
    runtime.dispatch_touch(down(20., f32::INFINITY)).unwrap();
    assert!(runtime.app().points.is_empty());
}

#[test]
fn active_modal_does_not_invoke_the_observer() {
    let mut runtime = fixture(true);
    runtime.dispatch(down(160., 160.)).unwrap();
    runtime.dispatch(up(160., 160.)).unwrap();
    assert!(runtime.app().points.is_empty());
}

#[derive(Default)]
struct DefaultApp {
    presses: usize,
}
impl Application for DefaultApp {
    type Message = ();
    fn update(&mut self, _: ()) {
        self.presses += 1;
    }
    fn view(&self) -> View<()> {
        View::new(Node::new(Role::Window, "Default").styled(Style::column())).children([View::new(
            Node::new(Role::Button, "Run").id("button").styled(
                Style::column()
                    .width(Length::Px(60.))
                    .height(Length::Px(40.)),
            ),
        )
        .on_press(())])
    }
}
#[test]
fn default_noop_app_keeps_ordinary_pointer_activation() {
    let mut runtime = Runtime::new(DefaultApp::default()).unwrap();
    runtime.render(200., 200., &mut Metrics).unwrap();
    runtime.dispatch(down(20., 20.)).unwrap();
    runtime.dispatch(up(20., 20.)).unwrap();
    assert_eq!(runtime.app().presses, 1);
}
