//! Space activates on key up; Enter keeps key down (issue #448).

use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Key, KeyPress, Modifiers, Runtime, View};

#[derive(Clone)]
enum Message {
    Press,
    Modal(bool),
    Disable,
}

#[derive(Default)]
struct App {
    presses: usize,
    modal: bool,
    disabled: bool,
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Press => self.presses += 1,
            Message::Modal(open) => self.modal = open,
            Message::Disable => self.disabled = true,
        }
    }

    fn view(&self) -> View<Message> {
        let button = |id: &str, disabled| {
            View::new(
                Node::new(Role::Button, id)
                    .id(id)
                    .disabled(disabled)
                    .styled(Style::column().height(Length::Px(40.))),
            )
            .on_press(Message::Press)
        };
        let modal = self.modal.then(|| {
            View::new(Node::new(Role::Dialog, "Dialog").id("modal"))
                .children([button("inside", false)])
                .modal_overlay(Message::Modal(false))
        });
        View::new(Node::new(Role::Window, "Test")).children(
            [button("first", self.disabled), button("second", false)]
                .into_iter()
                .chain(modal),
        )
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}

fn tab(runtime: &mut Runtime<App>, reverse: bool) {
    runtime.dispatch(Event::FocusNext { reverse }).unwrap();
}

fn fixture() -> Runtime<App> {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(240., 200., &mut Metrics).unwrap();
    tab(&mut runtime, false);
    assert_eq!(runtime.focused(), Some("first"));
    runtime
}

fn down(runtime: &mut Runtime<App>, key: Key) {
    if !runtime
        .key(&KeyPress::new(key, Modifiers::default()))
        .unwrap()
    {
        runtime.dispatch(Event::Activate).unwrap();
    }
}

#[test]
fn space_activates_on_release_and_enter_on_press() {
    let mut runtime = fixture();
    down(&mut runtime, Key::Space);
    assert_eq!(runtime.app().presses, 0);
    runtime.key_released(&Key::Space);
    assert_eq!(runtime.app().presses, 1);
    // A second release does nothing.
    runtime.key_released(&Key::Space);
    assert_eq!(runtime.app().presses, 1);

    down(&mut runtime, Key::Enter);
    assert_eq!(runtime.app().presses, 2);
    runtime.key_released(&Key::Enter);
    assert_eq!(runtime.app().presses, 2);
}

/// Hold Space, interrupt, release. Nothing may activate.
fn cancelled_by(name: &str, interrupt: impl FnOnce(&mut Runtime<App>)) {
    let mut runtime = fixture();
    down(&mut runtime, Key::Space);
    interrupt(&mut runtime);
    runtime.render(240., 200., &mut Metrics).unwrap();
    runtime.key_released(&Key::Space);
    assert_eq!(runtime.app().presses, 0, "{name}");
}

#[test]
fn blur_focus_change_and_modal_change_cancel_a_held_space() {
    cancelled_by("blur", |r| {
        r.dispatch(Event::Blur).unwrap();
    });
    cancelled_by("window deactivated", |r| {
        r.window_deactivated().unwrap();
    });
    cancelled_by("focus change", |r| tab(r, false));
    cancelled_by("focus away and back", |r| {
        tab(r, false);
        tab(r, true);
        assert_eq!(r.focused(), Some("first"));
    });
    cancelled_by("escape", |r| {
        r.dispatch(Event::Cancel).unwrap();
    });
    cancelled_by("modal opens", |r| {
        r.apply(Message::Modal(true)).unwrap();
    });
    cancelled_by("modal opens and closes", |r| {
        r.apply(Message::Modal(true)).unwrap();
        r.apply(Message::Modal(false)).unwrap();
    });
    cancelled_by("disabled", |r| {
        r.apply(Message::Disable).unwrap();
    });
}

#[test]
fn repeats_of_a_held_space_never_activate() {
    let mut runtime = fixture();
    down(&mut runtime, Key::Space);
    tab(&mut runtime, false);
    let repeat = KeyPress::new(Key::Space, Modifiers::default()).with_repeat(true);
    for _ in 0..3 {
        if !runtime.key(&repeat).unwrap() {
            runtime.dispatch(Event::Activate).unwrap();
        }
    }
    runtime.key_released(&Key::Space);
    assert_eq!(runtime.app().presses, 0);
}

#[test]
fn try_release_key_reports_the_activation() {
    let mut runtime = fixture();
    down(&mut runtime, Key::Space);
    assert!(runtime.try_release_key(&Key::Space).unwrap());
    assert_eq!(runtime.app().presses, 1);
    assert!(!runtime.try_release_key(&Key::Space).unwrap());
}

/// Semantic drivers have no key release.
#[test]
fn activation_without_a_held_key_is_immediate() {
    let mut runtime = fixture();
    runtime.dispatch(Event::Activate).unwrap();
    assert_eq!(runtime.app().presses, 1);
    down(&mut runtime, Key::Space);
    assert!(runtime.activate("first").unwrap());
    assert_eq!(runtime.app().presses, 2);
    runtime.key_released(&Key::Space);
    assert_eq!(runtime.app().presses, 2);
}
