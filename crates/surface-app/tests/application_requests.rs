//! Focus and reveal requests that an application returns from its hooks.
use surface::{Insets, Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, ImeEvent, Runtime, View};

#[derive(Clone)]
enum Message {
    Focus(&'static str),
    Reveal(&'static str),
    Edited(String),
    Modal(bool),
}

#[derive(Default)]
struct App {
    focus: Option<String>,
    focus_takes: usize,
    reveal: Option<String>,
    reveal_everywhere: bool,
    modal: bool,
    disabled: bool,
    text: String,
    viewport_log: Vec<String>,
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Focus(id) => self.focus = Some(id.into()),
            Message::Reveal(id) => self.reveal = Some(id.into()),
            Message::Edited(text) => self.text = text,
            Message::Modal(open) => self.modal = open,
        }
    }

    fn viewport_focus(&mut self, focused: Option<&str>) {
        self.viewport_log
            .push(format!("focus:{}", focused.unwrap_or("-")));
    }

    fn viewport_changed(&mut self, width: f32, _height: f32) -> bool {
        self.viewport_log.push(format!("viewport:{width}"));
        false
    }

    fn take_focus_request(&mut self) -> Option<String> {
        self.focus_takes += 1;
        self.focus.take()
    }

    fn take_reveal_request(&mut self) -> Option<String> {
        self.reveal.take()
    }

    fn reveal_all_scroll_ancestors(&self, _target: &str) -> bool {
        self.reveal_everywhere
    }

    fn view(&self) -> View<Message> {
        let button = |id: &'static str| {
            View::new(
                Node::new(Role::Button, id)
                    .id(id)
                    .text(id)
                    .styled(Style::default().height(Length::Px(40.))),
            )
            .on_press(Message::Focus("last"))
        };
        let spacer = |height: f32| {
            View::new(
                Node::new(Role::Group, "spacer")
                    .styled(Style::default().height(Length::Px(height))),
            )
        };
        let inner = View::new(
            Node::new(Role::Group, "inner")
                .id("inner")
                .styled(Style::column().height(Length::Px(90.)).clip(true)),
        )
        .children([button("first"), spacer(180.), button("last")]);
        let mut children = vec![
            View::new(
                Node::new(Role::TextInput, "Draft")
                    .id("draft")
                    .text(&self.text)
                    .styled(Style::default().height(Length::Px(40.))),
            )
            .on_input(Message::Edited),
            spacer(120.),
            inner,
            View::new(
                Node::new(Role::Button, "Off")
                    .id("off")
                    .text("Off")
                    .disabled(self.disabled)
                    .styled(Style::default().height(Length::Px(40.))),
            )
            .on_press(Message::Modal(false)),
            View::new(
                Node::new(Role::Text, "Label")
                    .id("label")
                    .text("Label")
                    .styled(Style::default().height(Length::Px(20.))),
            ),
        ];
        if self.modal {
            children.push(
                View::new(
                    Node::new(Role::Dialog, "Dialog").id("dialog").styled(
                        Style::column()
                            .height(Length::Px(80.))
                            .fixed(Insets::all(0.)),
                    ),
                )
                .modal(Message::Modal(false))
                .children([View::new(
                    Node::new(Role::Button, "Close")
                        .id("close")
                        .text("Close")
                        .styled(Style::default().height(Length::Px(40.))),
                )
                .on_press(Message::Modal(false))]),
            );
        }
        View::new(
            Node::new(Role::Window, "Requests")
                .id("root")
                .styled(Style::column().clip(true)),
        )
        .children(children)
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size / 2., size * 1.5)
    }
}

fn scroll_y(runtime: &Runtime<App>, id: &str) -> f32 {
    let node = runtime.dom().by_id(id).unwrap();
    runtime.dom().get(node).unwrap().style().scroll_y
}

fn fully_inside(runtime: &Runtime<App>, id: &str, ancestor: &str) -> bool {
    let computed = runtime.computed().unwrap();
    let bounds = |id: &str| computed.nodes[runtime.dom().by_id(id).unwrap().index()].bounds;
    let (target, viewport) = (bounds(id), bounds(ancestor));
    target.y >= viewport.y && target.y + target.height <= viewport.y + viewport.height
}

#[test]
fn a_focus_request_moves_focus_after_the_rebuild_and_is_taken_once() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);
    let takes = runtime.app().focus_takes;

    runtime.apply(Message::Focus("last")).unwrap();
    assert_eq!(runtime.focused(), Some("last"));
    assert_eq!(runtime.app().focus_takes, takes + 1);
    assert!(runtime.app().focus.is_none());

    // The next frame reveals the new focus in both scroll ancestors.
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(scroll_y(&runtime, "inner") > 0.);
    assert!(fully_inside(&runtime, "last", "inner"));
    assert!(fully_inside(&runtime, "last", "root"));
}

#[test]
fn a_focus_request_wins_over_the_press_that_caused_it() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    // `first` posts a request to focus `last` when it is activated.
    assert!(runtime.activate("first").unwrap());
    assert_eq!(runtime.focused(), Some("last"));
}

#[test]
fn an_invalid_focus_request_is_dropped_and_keeps_focus() {
    let mut runtime = Runtime::new(App {
        disabled: true,
        ..App::default()
    })
    .unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("first"));

    for target in ["missing", "label", "off"] {
        runtime.apply(Message::Focus(target)).unwrap();
        assert_eq!(runtime.focused(), Some("first"), "{target}");
        assert!(runtime.app().focus.is_none(), "{target} was not consumed");
    }
}

#[test]
fn a_focus_request_outside_the_modal_scope_is_dropped() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Modal(true)).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("close"));

    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("close"));
    runtime.apply(Message::Focus("close")).unwrap();
    assert_eq!(runtime.focused(), Some("close"));
}

/// Focus `draft` and start an IME composition in it.
fn composing_in_draft() -> Runtime<App> {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("draft")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ka".into(),
            selection: None,
        }))
        .unwrap();
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "ka"
    );
    runtime
}

#[test]
fn a_focus_request_waits_for_a_pending_composition_to_be_committed() {
    let mut runtime = composing_in_draft();
    let takes = runtime.app().focus_takes;

    // The rebuild does not take the request, so the composition stays.
    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "ka"
    );
    assert_eq!(runtime.app().focus_takes, takes);
    assert_eq!(runtime.app().focus.as_deref(), Some("first"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    // The commit reaches the application first. Its rebuild moves focus.
    runtime
        .dispatch(Event::Ime(ImeEvent::Commit("\u{304b}".into())))
        .unwrap();
    assert_eq!(runtime.app().text, "\u{304b}");
    assert_eq!(runtime.focused(), Some("first"));
    assert_eq!(runtime.app().focus_takes, takes + 1);
    assert!(runtime.app().focus.is_none());
}

#[test]
fn a_focus_request_is_taken_when_the_user_cancels_the_composition() {
    let mut runtime = composing_in_draft();
    let takes = runtime.app().focus_takes;
    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    // A cancelled composition sends no message, so nothing rebuilds. The
    // runtime takes the request right after the event.
    assert!(runtime.dispatch(Event::Ime(ImeEvent::Cancel)).unwrap());
    assert!(runtime.editor("draft").unwrap().composition().is_none());
    assert_eq!(runtime.app().text, "");
    assert_eq!(runtime.focused(), Some("first"));
    assert_eq!(runtime.app().focus_takes, takes + 1);

    // Nothing is left to take after later events.
    runtime.dispatch(Event::Blur).unwrap();
    assert_eq!(runtime.app().focus_takes, takes + 1);
}

#[test]
fn an_event_during_a_composition_does_not_take_the_focus_request() {
    let mut runtime = composing_in_draft();
    let takes = runtime.app().focus_takes;
    runtime.apply(Message::Focus("first")).unwrap();

    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "kan".into(),
            selection: None,
        }))
        .unwrap();
    runtime.dispatch(Event::PointerLeave).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "kan"
    );
    assert_eq!(runtime.app().focus_takes, takes);
    assert_eq!(runtime.app().focus.as_deref(), Some("first"));
}

#[test]
fn a_focus_request_for_the_composing_input_keeps_its_composition() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("draft")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "ka"
    );

    runtime
        .dispatch(Event::Ime(ImeEvent::Commit("\u{304b}".into())))
        .unwrap();
    assert_eq!(runtime.app().text, "\u{304b}");
    assert_eq!(runtime.focused(), Some("draft"));
    assert!(runtime.app().focus.is_none());
}

#[test]
fn a_reveal_request_scrolls_the_nearest_ancestor_without_moving_focus() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("draft")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
    assert_eq!(scroll_y(&runtime, "root"), 0.);

    runtime.apply(Message::Reveal("last")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert!(runtime.app().reveal.is_none());
    assert!(scroll_y(&runtime, "inner") > 0.);
    assert!(fully_inside(&runtime, "last", "inner"));
    assert_eq!(scroll_y(&runtime, "root"), 0.);
}

#[test]
fn a_reveal_request_can_scroll_every_ancestor() {
    let mut runtime = Runtime::new(App {
        reveal_everywhere: true,
        ..App::default()
    })
    .unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Reveal("last")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);
    assert!(scroll_y(&runtime, "inner") > 0.);
    assert!(scroll_y(&runtime, "root") > 0.);
    assert!(fully_inside(&runtime, "last", "inner"));
    assert!(fully_inside(&runtime, "last", "root"));
}

#[test]
fn a_reveal_request_for_a_missing_or_out_of_scope_target_is_dropped() {
    let mut runtime = Runtime::new(App {
        reveal_everywhere: true,
        ..App::default()
    })
    .unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Reveal("missing")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(runtime.app().reveal.is_none());
    assert_eq!(scroll_y(&runtime, "inner"), 0.);

    runtime.apply(Message::Modal(true)).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Reveal("last")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(runtime.app().reveal.is_none());
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
    assert_eq!(scroll_y(&runtime, "root"), 0.);
}

#[test]
fn viewport_focus_runs_just_before_each_viewport_change() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("first")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.render(500., 400., &mut Metrics).unwrap();
    assert_eq!(
        runtime.app().viewport_log,
        ["focus:-", "viewport:300", "focus:first", "viewport:500"]
    );
}
