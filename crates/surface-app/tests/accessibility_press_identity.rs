use surface::{Insets, Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    AccessibilityActivationResult, AccessibilityActivationTarget, AccessibilityPress, Application,
    Event, Runtime, View,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Button,
    Absent,
    Disabled,
    Modal,
    OtherRole,
    Clipped,
    Invalid,
    /// `on_accessible_press` and then `on_press`.
    Overridden,
    /// `on_press` and then `on_accessible_press`.
    Leased,
    /// `on_press` with `accessible_activation`.
    Ordinary,
}

#[derive(Clone)]
enum Message {
    Change(Shape),
    Replace,
    Stop(u32),
}

struct App {
    shape: Shape,
    job: u32,
    stop: AccessibilityPress<Message>,
    cancelled: Vec<u32>,
}

impl App {
    fn new() -> Self {
        Self {
            shape: Shape::Button,
            job: 1,
            stop: AccessibilityPress::new(Message::Stop(1)),
            cancelled: Vec::new(),
        }
    }
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Change(shape) => self.shape = shape,
            Message::Replace => {
                self.job += 1;
                self.stop = AccessibilityPress::new(Message::Stop(self.job));
            }
            Message::Stop(job) if job == self.job => self.cancelled.push(job),
            Message::Stop(_) => {}
        }
    }

    fn view(&self) -> View<Message> {
        let root = View::new(Node::new(Role::Window, "Window"));
        if self.shape == Shape::Absent {
            return root;
        }
        let button = || {
            let mut style = Style::default().height(Length::Px(48.));
            if self.shape == Shape::Clipped {
                style = style.absolute(Insets {
                    top: Length::Px(180.),
                    ..Default::default()
                });
            }
            let role = if self.shape == Shape::OtherRole {
                Role::Tab
            } else {
                Role::Button
            };
            let view = View::new(
                Node::new(role, "Stop")
                    .id("stop")
                    .disabled(self.shape == Shape::Disabled)
                    .styled(style),
            );
            let ordinary = Message::Stop(self.job);
            match self.shape {
                Shape::Overridden => view
                    .on_accessible_press(self.stop.clone())
                    .on_press(ordinary),
                Shape::Leased => view
                    .on_press(Message::Change(Shape::Absent))
                    .on_accessible_press(self.stop.clone()),
                Shape::Ordinary => view.on_press(ordinary).accessible_activation(),
                _ => view.on_accessible_press(self.stop.clone()),
            }
        };
        match self.shape {
            Shape::Modal => root.children([
                button(),
                View::new(Node::new(Role::Dialog, "Modal").id("modal"))
                    .modal(Message::Change(Shape::Button)),
            ]),
            Shape::Invalid => root.children([button(), button()]),
            _ => root.children([button()]),
        }
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}

fn make() -> Runtime<App> {
    let mut runtime = Runtime::new(App::new()).unwrap();
    render(&mut runtime);
    runtime
}

fn render(runtime: &mut Runtime<App>) {
    runtime.render(160., 120., &mut Metrics).unwrap();
}

fn target(runtime: &Runtime<App>) -> AccessibilityActivationTarget {
    let id = runtime.dom().by_id("stop").unwrap();
    runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(id)
        .unwrap()
}

#[test]
fn host_can_keep_a_leased_identity_but_must_refresh_its_frame_target() {
    let mut runtime = make();
    let before = target(&runtime);
    runtime.wake().unwrap();
    render(&mut runtime);
    let current = target(&runtime);
    assert!(current.publication_id().is_some());
    assert_eq!(before.publication_id(), current.publication_id());
    assert_eq!(
        runtime.accessibility_activate(&before).unwrap(),
        AccessibilityActivationResult::Rejected
    );
    assert_eq!(
        runtime.accessibility_activate(&current).unwrap(),
        AccessibilityActivationResult::Activated
    );
    assert_eq!(runtime.app().cancelled, [1]);
}

#[test]
fn removal_scope_change_disabling_or_role_change_retires_identity_even_without_a_frame() {
    for shape in [
        Shape::Absent,
        Shape::Disabled,
        Shape::Modal,
        Shape::OtherRole,
    ] {
        let mut runtime = make();
        let before = target(&runtime);
        runtime.apply(Message::Change(shape)).unwrap();
        runtime.apply(Message::Change(Shape::Button)).unwrap();
        render(&mut runtime);
        let restored = target(&runtime);
        assert_ne!(before.publication_id(), restored.publication_id());
        assert_eq!(
            runtime.accessibility_activate(&before).unwrap(),
            AccessibilityActivationResult::Rejected
        );
        assert!(runtime.app().cancelled.is_empty());
    }
}

#[test]
fn replacement_failed_frames_and_clipping_retire_the_offered_identity() {
    let mut runtime = make();
    let first = target(&runtime);
    runtime.apply(Message::Replace).unwrap();
    render(&mut runtime);
    let second = target(&runtime);
    assert_ne!(first.publication_id(), second.publication_id());
    assert_eq!(
        runtime.accessibility_activate(&first).unwrap(),
        AccessibilityActivationResult::Rejected
    );

    assert!(runtime.apply(Message::Change(Shape::Invalid)).is_err());
    runtime.apply(Message::Change(Shape::Button)).unwrap();
    render(&mut runtime);
    let recovered = target(&runtime);
    assert_ne!(second.publication_id(), recovered.publication_id());
    assert!(runtime.render(f32::NAN, 120., &mut Metrics).is_err());
    render(&mut runtime);
    let after_failure = target(&runtime);
    assert_ne!(recovered.publication_id(), after_failure.publication_id());

    runtime.apply(Message::Change(Shape::Clipped)).unwrap();
    render(&mut runtime);
    // The clipped control is still in the view, but it offers no press.
    let clipped = runtime.dom().by_id("stop").unwrap();
    assert!(runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(clipped)
        .is_none());
    runtime.apply(Message::Change(Shape::Button)).unwrap();
    render(&mut runtime);
    let after_clip = target(&runtime);
    assert_ne!(after_failure.publication_id(), after_clip.publication_id());
    assert_eq!(
        runtime.accessibility_activate(&after_clip).unwrap(),
        AccessibilityActivationResult::Activated
    );
    assert_eq!(runtime.app().cancelled, [2]);
}

#[test]
fn held_pointer_cannot_press_a_replacement_lease_at_the_same_location() {
    let mut runtime = make();
    runtime
        .dispatch(Event::PointerDown { x: 20., y: 20. })
        .unwrap();
    runtime.apply(Message::Replace).unwrap();
    render(&mut runtime);
    runtime
        .dispatch(Event::PointerUp { x: 20., y: 20. })
        .unwrap();
    assert!(runtime.app().cancelled.is_empty());
    runtime
        .dispatch(Event::PointerDown { x: 20., y: 20. })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp { x: 20., y: 20. })
        .unwrap();
    assert_eq!(runtime.app().cancelled, [2]);
}

#[test]
fn the_last_press_binding_decides_whether_the_press_is_leased() {
    let mut runtime = make();
    assert!(target(&runtime).publication_id().is_some());

    // An ordinary press replaces the handle. The press is still offered.
    runtime.apply(Message::Change(Shape::Overridden)).unwrap();
    render(&mut runtime);
    let overridden = target(&runtime);
    assert_eq!(overridden.publication_id(), None);
    assert_eq!(
        runtime.accessibility_activate(&overridden).unwrap(),
        AccessibilityActivationResult::Activated
    );
    assert_eq!(runtime.app().cancelled, [1]);

    // A handle replaces an ordinary press and its message.
    runtime.apply(Message::Change(Shape::Leased)).unwrap();
    render(&mut runtime);
    let leased = target(&runtime);
    assert!(leased.publication_id().is_some());
    assert_eq!(
        runtime.accessibility_activate(&leased).unwrap(),
        AccessibilityActivationResult::Activated
    );
    assert_eq!(runtime.app().cancelled, [1, 1]);
    assert!(runtime.app().shape == Shape::Leased);
}

#[test]
fn an_ordinary_accessible_press_has_no_publication_identity() {
    let mut runtime = make();
    runtime.apply(Message::Change(Shape::Ordinary)).unwrap();
    render(&mut runtime);
    let ordinary = target(&runtime);
    assert_eq!(ordinary.publication_id(), None);
    runtime.wake().unwrap();
    render(&mut runtime);
    assert_eq!(target(&runtime).publication_id(), None);
    assert_eq!(
        runtime.accessibility_activate(&target(&runtime)).unwrap(),
        AccessibilityActivationResult::Activated
    );
    assert_eq!(runtime.app().cancelled, [1]);
}
