//! Keyboard focus across an inactive window.
use std::{cell::RefCell, rc::Rc};
use surface::{DisplayList, Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    AccessibilityFocusResult, Application, Event, ImeEvent, Key, KeyPress, Modifiers, Queue,
    Runtime, TextOptions, View,
};

#[derive(Clone, Debug, PartialEq)]
enum Message {
    Text(String),
    Notes(String),
    Key(char),
    Press(&'static str),
    Focus(&'static str),
    Terminal(State),
    Modal(bool),
    Context,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum State {
    #[default]
    Shown,
    Disabled,
    Removed,
}

#[derive(Default)]
struct App {
    queue: Rc<RefCell<Option<Queue<Message>>>>,
    text: String,
    notes: String,
    keys: String,
    presses: Vec<&'static str>,
    terminal: State,
    modal: bool,
    /// The view is one button above more content than the window holds.
    tall: bool,
}

impl Application for App {
    type Message = Message;

    fn attach_queue(&mut self, queue: Queue<Message>) {
        *self.queue.borrow_mut() = Some(queue);
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Text(text) => self.text = text,
            Message::Notes(notes) => self.notes = notes,
            Message::Key(key) => self.keys.push(key),
            Message::Press(id) => self.presses.push(id),
            Message::Focus(id) => self.queue.borrow().as_ref().expect("queue").focus(id),
            Message::Terminal(state) => self.terminal = state,
            Message::Modal(open) => self.modal = open,
            Message::Context => {}
        }
    }

    fn view(&self) -> View<Message> {
        if self.tall {
            let spacer =
                Node::new(Role::Group, "").styled(Style::default().height(Length::Px(900.)));
            return View::new(
                Node::new(Role::Window, "Page")
                    .id("page")
                    .styled(Style::column().clip(true)),
            )
            .children([
                View::new(row(Role::Button, "top", "top")),
                View::new(spacer),
            ]);
        }
        let field = View::new(row(Role::TextInput, "Name", "name").text(&self.text))
            .on_input(Message::Text);
        let notes = View::new(
            Node::new(Role::TextInput, "Notes")
                .id("notes")
                .text(&self.notes)
                .styled(Style::column().height(Length::Px(48.)).line_height(24.)),
        )
        .text_options(TextOptions {
            multiline: true,
            ..TextOptions::default()
        })
        .multiline_text_viewport_from("notes-view", surface::TextAlignment::Left)
        .on_input(Message::Notes);
        let button = |id: &'static str| {
            View::new(row(Role::Button, id, id).keyboard_focus_only()).on_press(Message::Press(id))
        };
        let viewport = View::new(
            Node::new(Role::Group, "").id("notes-view").styled(
                Style::column()
                    .width(Length::Px(200.))
                    .height(Length::Px(48.))
                    .absolute(surface::Insets {
                        left: Length::Px(0.),
                        top: Length::Px(24.),
                        ..surface::Insets::default()
                    }),
            ),
        )
        .without_interaction(None);
        let other = button("other").on_context_menu(|_| Message::Context);
        let mut children = vec![field, notes, viewport, button("save"), other];
        if self.terminal != State::Removed {
            children.push(
                View::new(
                    row(Role::Button, "Terminal", "terminal")
                        .disabled(self.terminal == State::Disabled),
                )
                .on_key(|press| match &press.key {
                    Key::Character(text) => text.chars().next().map(Message::Key),
                    _ => None,
                }),
            );
        }
        if self.modal {
            children.push(
                View::new(Node::new(Role::Dialog, "Dialog").id("dialog"))
                    .children([button("confirm")])
                    .modal(Message::Modal(false)),
            );
        }
        View::new(Node::new(Role::Window, "Page")).children(children)
    }
}

/// A node with an extent, so it can be hit and reached with Tab.
fn row(role: Role, name: &str, id: &str) -> Node {
    Node::new(role, name)
        .id(id)
        .styled(Style::default().height(Length::Px(24.)))
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size, size * 1.5)
    }
}

fn runtime() -> Runtime<App> {
    let mut runtime = Runtime::new(App::default()).unwrap();
    draw(&mut runtime);
    runtime
}

fn draw(runtime: &mut Runtime<App>) -> DisplayList {
    runtime.render(400., 600., &mut Metrics).unwrap()
}

/// What the app does outside input, as from a wake: post and apply a message.
fn post(runtime: &mut Runtime<App>, message: Message) {
    let queue = runtime.app().queue.borrow().clone().expect("queue");
    queue.post(message);
    runtime.flush().unwrap();
    draw(runtime);
}

fn center(runtime: &Runtime<App>, id: &str) -> (f32, f32) {
    let node = runtime.dom().by_id(id).unwrap();
    let bounds = runtime.computed().unwrap().nodes[node.index()].bounds;
    (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.)
}

fn click(runtime: &mut Runtime<App>, id: &str) {
    let (x, y) = center(runtime, id);
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    draw(runtime);
}

/// Focus without a press message, as the application does.
fn focus(runtime: &mut Runtime<App>, id: &'static str) {
    post(runtime, Message::Focus(id));
    assert_eq!(runtime.focused(), Some(id));
}

fn deactivate(runtime: &mut Runtime<App>) {
    runtime.window_deactivated().unwrap();
    draw(runtime);
}

fn activate(runtime: &mut Runtime<App>) {
    runtime.window_activated().unwrap();
    draw(runtime);
}

fn key(runtime: &mut Runtime<App>, text: &str) -> bool {
    runtime
        .key(&KeyPress::new(
            Key::Character(text.into()),
            Modifiers::default(),
        ))
        .unwrap()
}

#[test]
fn a_text_field_takes_text_again() {
    let mut runtime = runtime();
    focus(&mut runtime, "name");
    runtime.dispatch(Event::Text("a".into())).unwrap();
    deactivate(&mut runtime);
    assert_eq!(runtime.focused(), None);
    assert!(runtime.input_snapshot().is_none());
    assert!(!runtime.dispatch(Event::Text("lost".into())).unwrap());

    assert!(runtime.window_activated().unwrap());
    assert_eq!(runtime.focused(), Some("name"));
    // The host syncs the text input area right after this call.
    assert_eq!(runtime.input_snapshot().unwrap().id, "name");
    draw(&mut runtime);
    assert!(runtime.input_snapshot().unwrap().caret.is_some());
    runtime.dispatch(Event::Text("b".into())).unwrap();
    assert_eq!(runtime.app().text, "ab");
}

#[test]
fn a_key_handling_node_takes_keys_again() {
    let mut runtime = runtime();
    focus(&mut runtime, "terminal");
    deactivate(&mut runtime);
    assert!(!key(&mut runtime, "x"));
    activate(&mut runtime);
    assert_eq!(runtime.focused(), Some("terminal"));
    assert!(key(&mut runtime, "y"));
    assert_eq!(runtime.app().keys, "y");
    assert!(runtime.app().presses.is_empty());
}

#[test]
fn a_node_that_cannot_take_focus_again_is_not_restored() {
    for message in [
        Message::Terminal(State::Removed),
        Message::Terminal(State::Disabled),
        Message::Modal(true),
    ] {
        let mut runtime = runtime();
        focus(&mut runtime, "terminal");
        deactivate(&mut runtime);
        post(&mut runtime, message.clone());
        activate(&mut runtime);
        assert_ne!(runtime.focused(), Some("terminal"), "{message:?}");
        if message == Message::Modal(true) {
            assert_eq!(runtime.focused(), Some("confirm"));
        } else {
            assert_eq!(runtime.focused(), None);
            // The memory ends with this activation.
            post(&mut runtime, Message::Terminal(State::Shown));
            activate(&mut runtime);
            assert_eq!(runtime.focused(), None);
        }
    }
}

#[test]
fn a_modal_opened_while_inactive_returns_focus_when_it_closes() {
    for close_while_inactive in [true, false] {
        let mut runtime = runtime();
        focus(&mut runtime, "name");
        deactivate(&mut runtime);
        post(&mut runtime, Message::Modal(true));
        if close_while_inactive {
            post(&mut runtime, Message::Modal(false));
            activate(&mut runtime);
        } else {
            activate(&mut runtime);
            assert_eq!(runtime.focused(), Some("confirm"));
            post(&mut runtime, Message::Modal(false));
        }
        assert_eq!(runtime.focused(), Some("name"));
    }
}

#[test]
fn a_focus_request_wins() {
    // While inactive.
    let mut runtime = runtime();
    focus(&mut runtime, "name");
    deactivate(&mut runtime);
    post(&mut runtime, Message::Focus("other"));
    activate(&mut runtime);
    assert_eq!(runtime.focused(), Some("other"));

    // Still waiting at activation.
    deactivate(&mut runtime);
    runtime.app().queue.borrow().as_ref().unwrap().focus("save");
    runtime.window_activated().unwrap();
    assert_eq!(runtime.focused(), Some("save"));

    // Chosen while inactive, then removed: the older node does not come back.
    let mut runtime = self::runtime();
    focus(&mut runtime, "name");
    deactivate(&mut runtime);
    post(&mut runtime, Message::Focus("terminal"));
    post(&mut runtime, Message::Terminal(State::Removed));
    activate(&mut runtime);
    assert_eq!(runtime.focused(), None);
}

#[test]
fn a_request_that_waits_for_a_composition_wins() {
    let mut runtime = runtime();
    focus(&mut runtime, "name");
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓ".into(),
            selection: None,
        }))
        .unwrap();
    post(&mut runtime, Message::Focus("other"));
    assert_eq!(runtime.focused(), Some("name"));
    deactivate(&mut runtime);
    activate(&mut runtime);
    assert_eq!(runtime.focused(), Some("other"));
}

#[test]
fn a_click_wins_in_either_order() {
    // The host reports the activation before the click.
    let mut runtime = runtime();
    focus(&mut runtime, "name");
    deactivate(&mut runtime);
    runtime.window_activated().unwrap();
    // No frame between: the click still hits.
    let (x, y) = center(&runtime, "other");
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(runtime.focused(), Some("other"));
    assert_eq!(runtime.app().presses, ["other"]);

    // The click arrives first.
    deactivate(&mut runtime);
    click(&mut runtime, "save");
    activate(&mut runtime);
    assert_eq!(runtime.focused(), Some("save"));

    // A click on empty space also chooses.
    deactivate(&mut runtime);
    runtime
        .dispatch(Event::PointerDown { x: 399., y: 599. })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp { x: 399., y: 599. })
        .unwrap();
    activate(&mut runtime);
    assert_eq!(runtime.focused(), None);
}

#[test]
fn composition_stays_cancelled_and_a_new_one_works() {
    let mut runtime = runtime();
    focus(&mut runtime, "name");
    let preedit = |runtime: &mut Runtime<App>, text: &str| {
        runtime
            .dispatch(Event::Ime(ImeEvent::Preedit {
                text: text.into(),
                selection: None,
            }))
            .unwrap();
    };
    preedit(&mut runtime, "ㄓ");
    assert!(runtime.input_snapshot().unwrap().composing);
    deactivate(&mut runtime);
    activate(&mut runtime);
    let snapshot = runtime.input_snapshot().unwrap();
    assert!(!snapshot.composing);
    assert_eq!(snapshot.value, "");
    preedit(&mut runtime, "ㄨ");
    assert!(runtime.input_snapshot().unwrap().composing);
    runtime
        .dispatch(Event::Ime(ImeEvent::Commit("文".into())))
        .unwrap();
    assert_eq!(runtime.app().text, "文");
}

#[test]
fn selection_and_the_painted_frame_are_kept() {
    let mut runtime = runtime();
    focus(&mut runtime, "name");
    runtime.dispatch(Event::Text("surface".into())).unwrap();
    runtime
        .dispatch(Event::Select {
            anchor: 1,
            cursor: 4,
        })
        .unwrap();
    let before = draw(&mut runtime);
    deactivate(&mut runtime);
    assert_ne!(draw(&mut runtime), before);
    runtime.window_activated().unwrap();
    assert_eq!(draw(&mut runtime), before);
    assert_eq!(runtime.selected_text().as_deref(), Some("urf"));
}

#[test]
fn a_scrolled_multiline_field_does_not_move() {
    let mut runtime = runtime();
    focus(&mut runtime, "notes");
    runtime
        .dispatch(Event::Text("1\n2\n3\n4\n5\n6\n7\n8".into()))
        .unwrap();
    draw(&mut runtime);
    let (x, y) = center(&runtime, "notes-view");
    // Scroll away from the caret at the end of the text.
    assert!(runtime
        .dispatch(Event::Scroll {
            x,
            y,
            delta_x: 0.,
            delta_y: -40.,
        })
        .unwrap());
    let before = draw(&mut runtime);
    deactivate(&mut runtime);
    activate(&mut runtime);
    assert_eq!(draw(&mut runtime), before);
}

#[test]
fn focus_ring_visibility_is_kept() {
    // A keyboard focus has a ring.
    let mut runtime = runtime();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some("save"));
    let ring = draw(&mut runtime);
    deactivate(&mut runtime);
    activate(&mut runtime);
    assert_eq!(draw(&mut runtime), ring);

    // A pointer focus does not gain one.
    let mut runtime = self::runtime();
    click(&mut runtime, "save");
    runtime.dispatch(Event::PointerLeave).unwrap();
    let plain = draw(&mut runtime);
    assert_ne!(plain, ring);
    deactivate(&mut runtime);
    activate(&mut runtime);
    assert_eq!(draw(&mut runtime), plain);
    assert_eq!(runtime.app().presses, ["save"]);
}

#[test]
fn a_focused_node_that_was_scrolled_away_stays_away() {
    let mut runtime = Runtime::new(App {
        tall: true,
        ..App::default()
    })
    .unwrap();
    draw(&mut runtime);
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some("top"));
    draw(&mut runtime);
    assert!(runtime
        .dispatch(Event::Scroll {
            x: 10.,
            y: 300.,
            delta_x: 0.,
            delta_y: 200.,
        })
        .unwrap());
    let before = draw(&mut runtime);
    let scrolled = center(&runtime, "top");
    assert!(scrolled.1 < 0., "{scrolled:?}");
    deactivate(&mut runtime);
    activate(&mut runtime);
    assert_eq!(runtime.focused(), Some("top"));
    assert_eq!(center(&runtime, "top"), scrolled);
    assert_eq!(draw(&mut runtime), before);
}

#[test]
fn an_accessibility_focus_while_inactive_drops_the_older_node() {
    let mut runtime = runtime();
    focus(&mut runtime, "name");
    deactivate(&mut runtime);
    let node = runtime.dom().by_id("terminal").unwrap();
    let target = runtime
        .accessibility_frame()
        .unwrap()
        .focus_target(node)
        .unwrap();
    assert_eq!(
        runtime.accessibility_focus(&target).unwrap(),
        AccessibilityFocusResult::Moved
    );
    post(&mut runtime, Message::Terminal(State::Removed));
    activate(&mut runtime);
    assert_eq!(runtime.focused(), None);
}

#[test]
fn a_tab_while_inactive_wins() {
    let mut runtime = runtime();
    focus(&mut runtime, "save");
    deactivate(&mut runtime);
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some("name"));
    activate(&mut runtime);
    assert_eq!(runtime.focused(), Some("name"));
}

#[test]
fn a_context_press_while_inactive_does_not_hide_the_ring() {
    let mut runtime = runtime();
    for _ in 0..3 {
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
    }
    assert_eq!(runtime.focused(), Some("save"));
    let ring = draw(&mut runtime);
    deactivate(&mut runtime);
    // A secondary press hides keyboard feedback and moves no focus.
    let (x, y) = center(&runtime, "other");
    assert!(runtime.dispatch(Event::SecondaryDown { x, y }).unwrap());
    activate(&mut runtime);
    assert_eq!(runtime.focused(), Some("save"));
    assert_eq!(draw(&mut runtime), ring);
}

#[test]
fn repeated_events_are_harmless() {
    let mut runtime = runtime();
    assert!(!runtime.window_activated().unwrap());
    assert_eq!(runtime.focused(), None);
    focus(&mut runtime, "name");
    assert!(!runtime.window_activated().unwrap());
    assert_eq!(runtime.focused(), Some("name"));

    deactivate(&mut runtime);
    deactivate(&mut runtime);
    activate(&mut runtime);
    assert_eq!(runtime.focused(), Some("name"));
    assert!(!runtime.window_activated().unwrap());

    // A plain Blur after the activation is not undone by a later activation.
    runtime.dispatch(Event::Blur).unwrap();
    activate(&mut runtime);
    assert_eq!(runtime.focused(), None);
}
