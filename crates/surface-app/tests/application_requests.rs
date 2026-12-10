//! Focus and reveal requests that an application makes through its `Queue`.
use std::{cell::RefCell, rc::Rc};
use surface::{Insets, Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    AccessibilityActivationResult, AccessibilityFocusResult, Application, EditKey, Event,
    FocusNavigation, ImeEvent, Key, KeyPress, KeyboardScrollSession, Modifiers, Queue, Runtime,
    ScrollPage, ScrollTarget, View,
};

#[derive(Clone)]
enum Message {
    Focus(&'static str),
    Reveal(&'static str),
    RevealAll(&'static str),
    FocusAndReveal(&'static str, &'static str),
    RevealAndPage(&'static str),
    Edited(String),
    Modal(bool),
    Break(bool),
    Late(bool),
    /// Add the button `late` and ask for focus on it.
    LateAndFocus,
    /// The key handler of this control ran.
    Key(&'static str),
    Draft(Draft),
    /// Make these requests in the next call of the hook.
    OnWake(Request),
    OnViewport(Request),
    Nothing,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Draft {
    #[default]
    Shown,
    Disabled,
    Removed,
}

#[derive(Clone, Copy)]
enum Request {
    Focus(&'static str),
    Reveal(&'static str),
}

#[derive(Default)]
struct App {
    queue: Rc<RefCell<Option<Queue<Message>>>>,
    modal: bool,
    /// The dialog is in the flow of the root, not a fixed layer.
    modal_in_flow: bool,
    /// `inner` scrolls with the keyboard.
    scroller: bool,
    session: Option<KeyboardScrollSession>,
    disabled: bool,
    broken: bool,
    /// The view has the button `late`.
    late: bool,
    draft: Draft,
    /// The message of the button `off`.
    off: Option<Message>,
    /// The view has a row that overflows sideways only.
    row: bool,
    on_wake: Option<Request>,
    on_viewport: Option<Request>,
    keys: Vec<&'static str>,
    text: String,
    viewport_log: Vec<String>,
}

impl App {
    fn queue(&self) -> Queue<Message> {
        self.queue.borrow().clone().expect("queue")
    }

    fn request(&self, request: Request) {
        match request {
            Request::Focus(id) => self.queue().focus(id),
            Request::Reveal(id) => self.queue().reveal(id),
        }
    }
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Focus(id) => self.queue().focus(id),
            Message::Reveal(id) => self.queue().reveal(id),
            Message::RevealAll(id) => self.queue().reveal_in_all_scroll_ancestors(id),
            Message::FocusAndReveal(focus, reveal) => {
                self.queue().focus(focus);
                self.queue().reveal(reveal);
            }
            Message::RevealAndPage(id) => {
                let session = self.session.as_ref().expect("session");
                self.queue().reveal(id);
                self.queue()
                    .scroll_page("inner", "inner", session, ScrollPage::PageDown);
            }
            Message::Edited(text) => self.text = text,
            Message::Modal(open) => self.modal = open,
            Message::Break(broken) => self.broken = broken,
            Message::Late(late) => self.late = late,
            Message::LateAndFocus => {
                self.late = true;
                self.queue().focus("late");
            }
            Message::Key(id) => self.keys.push(id),
            Message::Draft(draft) => self.draft = draft,
            Message::OnWake(request) => self.on_wake = Some(request),
            Message::OnViewport(request) => self.on_viewport = Some(request),
            Message::Nothing => {}
        }
    }

    fn wake(&mut self) {
        if let Some(request) = self.on_wake.take() {
            self.request(request);
        }
    }

    fn viewport_focus(&mut self, focused: Option<&str>) {
        self.viewport_log
            .push(format!("focus:{}", focused.unwrap_or("-")));
    }

    fn viewport_changed(&mut self, width: f32, _height: f32) -> bool {
        self.viewport_log.push(format!("viewport:{width}"));
        if let Some(request) = self.on_viewport.take() {
            self.request(request);
        }
        false
    }

    fn view(&self) -> View<Message> {
        let node = |id: &'static str| {
            Node::new(Role::Button, id)
                .id(id)
                .text(id)
                .styled(Style::default().height(Length::Px(40.)))
        };
        let button = |id: &'static str| View::new(node(id)).on_press(Message::Focus("last"));
        let spacer = |height: f32| {
            View::new(
                Node::new(Role::Group, "spacer")
                    .styled(Style::default().height(Length::Px(height))),
            )
        };
        let mut inner = Node::new(Role::Group, "inner")
            .id("inner")
            .styled(Style::column().height(Length::Px(90.)).clip(true));
        if self.scroller {
            inner = inner.tab_index(0);
        }
        let mut inner = View::new(inner).children([
            button("first"),
            spacer(90.),
            button("mid"),
            spacer(90.),
            button("last"),
        ]);
        if self.scroller {
            inner = inner.keyboard_scroll(true);
        }
        if let Some(session) = &self.session {
            inner = inner.keyboard_scroll_session(session.clone());
        }
        // The message of each control asks for `last`, or for nothing. The
        // control itself names `first` as the focus target.
        let then_focus = |id: &'static str, message: Message| {
            let key = message.clone();
            View::new(node(id))
                .on_press_then_focus(message, "first")
                .on_focus_navigation(move |edit| {
                    (edit == EditKey::Down).then(|| FocusNavigation {
                        target: "first".into(),
                        message: key.clone(),
                    })
                })
        };
        // Enter reports the key. Escape and Tab make a focus request.
        let draft = View::new(
            Node::new(Role::TextInput, "Draft")
                .id("draft")
                .text(&self.text)
                .disabled(self.draft == Draft::Disabled)
                .styled(Style::default().height(Length::Px(40.))),
        )
        .on_input(Message::Edited)
        .on_key(|press| match press.key {
            Key::Enter => Some(Message::Key("draft")),
            Key::Escape => Some(Message::LateAndFocus),
            Key::Tab => Some(Message::Focus("late")),
            _ => None,
        });
        let mut children = vec![
            if self.draft == Draft::Removed {
                spacer(40.)
            } else {
                draft
            },
            spacer(120.),
            inner,
            View::new(
                Node::new(Role::Button, "Off")
                    .id("off")
                    .text("Off")
                    .disabled(self.disabled)
                    .styled(Style::default().height(Length::Px(40.))),
            )
            .on_press(self.off.clone().unwrap_or(Message::Modal(false)))
            .accessible_activation()
            .on_key(|press| (press.key == Key::Escape).then_some(Message::Key("off"))),
            View::new(
                Node::new(Role::Text, "Label")
                    .id("label")
                    .text("Label")
                    .styled(Style::default().height(Length::Px(20.))),
            ),
            then_focus("jump", Message::Focus("last")),
            then_focus("plain", Message::Nothing),
            then_focus("stray", Message::Focus("missing")),
            // The card clips, but its content fits. It cannot scroll.
            View::new(
                Node::new(Role::Group, "Card")
                    .id("card")
                    .styled(Style::column().clip(true)),
            )
            .children([button("carded")]),
        ];
        if self.row {
            let wide = |id: &'static str| {
                View::new(
                    node(id).styled(
                        Style::default()
                            .width(Length::Px(250.))
                            .height(Length::Px(40.)),
                    ),
                )
            };
            children.push(
                View::new(
                    Node::new(Role::Group, "Row")
                        .id("row")
                        .styled(Style::row().clip(true)),
                )
                .children([wide("row-first"), wide("row-mid"), wide("row-last")]),
            );
        }
        if self.late {
            children.push(button("late"));
        }
        if self.broken {
            children.push(View::new(Node::new(Role::Group, "Twin").id("draft")));
        }
        if self.modal {
            let style = Style::column().height(Length::Px(80.));
            let mut dialog = vec![View::new(node("close")).on_press(Message::Modal(false))];
            let style = if self.modal_in_flow {
                dialog.extend([spacer(180.), button("deep")]);
                style.clip(true)
            } else {
                style.fixed(Insets::all(0.))
            };
            children.push(
                View::new(Node::new(Role::Dialog, "Dialog").id("dialog").styled(style))
                    .modal(Message::Modal(false))
                    .children(dialog),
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

fn start(app: App) -> Runtime<App> {
    let slot = app.queue.clone();
    let runtime = Runtime::new(app).unwrap();
    *slot.borrow_mut() = Some(runtime.queue());
    runtime
}

fn scroll_y(runtime: &Runtime<App>, id: &str) -> f32 {
    let node = runtime.dom().by_id(id).unwrap();
    runtime.dom().get(node).unwrap().style().scroll_y
}

fn scroll_x(runtime: &Runtime<App>, id: &str) -> f32 {
    let node = runtime.dom().by_id(id).unwrap();
    runtime.dom().get(node).unwrap().style().scroll_x
}

/// Press and release the pointer on the middle of a node.
fn click(runtime: &mut Runtime<App>, id: &str) {
    let node = runtime.dom().by_id(id).unwrap();
    let bounds = runtime.computed().unwrap().nodes[node.index()].bounds;
    let (x, y) = (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.);
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
}

fn press(key: Key) -> KeyPress {
    KeyPress::new(key, Modifiers::default())
}

fn fully_inside(runtime: &Runtime<App>, id: &str, ancestor: &str) -> bool {
    let computed = runtime.computed().unwrap();
    let bounds = |id: &str| computed.nodes[runtime.dom().by_id(id).unwrap().index()].bounds;
    let (target, viewport) = (bounds(id), bounds(ancestor));
    target.y >= viewport.y && target.y + target.height <= viewport.y + viewport.height
}

fn preedit(runtime: &mut Runtime<App>, text: &str) {
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: text.into(),
            selection: None,
        }))
        .unwrap();
}

fn key(runtime: &mut Runtime<App>, key: EditKey) -> bool {
    runtime
        .dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false,
        })
        .unwrap()
}

#[test]
fn a_focus_request_moves_focus_after_the_rebuild_and_runs_once() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);

    runtime.apply(Message::Focus("last")).unwrap();
    assert_eq!(runtime.focused(), Some("last"));

    // The next frame reveals the new focus in both scroll ancestors.
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(scroll_y(&runtime, "inner") > 0.);
    assert!(fully_inside(&runtime, "last", "inner"));
    assert!(fully_inside(&runtime, "last", "root"));

    // The request is gone. A later rebuild does not move focus again.
    runtime.activate("off").unwrap();
    assert_eq!(runtime.focused(), Some("off"));
    runtime.apply(Message::Nothing).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("off"));
}

#[test]
fn a_focus_request_outside_an_update_waits_for_the_next_frame() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.queue().focus("first");
    assert_eq!(runtime.focused(), None);
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("first"));
}

#[test]
fn the_latest_focus_request_replaces_an_earlier_one() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.queue().focus("first");
    runtime.queue().focus("last");
    runtime.apply(Message::Nothing).unwrap();
    assert_eq!(runtime.focused(), Some("last"));
}

#[test]
fn a_focus_request_wins_over_the_press_that_caused_it() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    // `first` posts a request to focus `last` when it is activated.
    assert!(runtime.activate("first").unwrap());
    assert_eq!(runtime.focused(), Some("last"));
}

#[test]
fn a_focus_request_wins_over_the_focus_target_of_its_press() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    // `jump` names `first` as its focus target. Its message asks for `last`.
    assert!(runtime.activate("jump").unwrap());
    assert_eq!(runtime.focused(), Some("last"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("last"));
}

#[test]
fn a_focus_request_wins_over_the_target_of_its_navigation_key() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("jump")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert!(key(&mut runtime, EditKey::Down));
    assert_eq!(runtime.focused(), Some("last"));
}

#[test]
fn a_press_without_a_valid_focus_request_keeps_its_focus_target() {
    for (control, reason) in [("plain", "no request"), ("stray", "a dropped request")] {
        let mut runtime = start(App::default());
        runtime.render(300., 400., &mut Metrics).unwrap();
        assert!(runtime.activate(control).unwrap());
        assert_eq!(runtime.focused(), Some("first"), "{reason}");

        runtime.apply(Message::Focus(control)).unwrap();
        runtime.render(300., 400., &mut Metrics).unwrap();
        assert!(key(&mut runtime, EditKey::Down));
        assert_eq!(runtime.focused(), Some("first"), "{reason}, by key");
    }
}

#[test]
fn an_invalid_focus_request_is_dropped_and_keeps_focus() {
    let mut runtime = start(App {
        disabled: true,
        ..App::default()
    });
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("first"));

    for target in ["missing", "label", "off"] {
        runtime.apply(Message::Focus(target)).unwrap();
        assert_eq!(runtime.focused(), Some("first"), "{target}");
    }
}

#[test]
fn a_focus_request_does_not_wait_for_its_target_to_appear() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("first")).unwrap();
    runtime.apply(Message::Focus("late")).unwrap();
    assert_eq!(runtime.focused(), Some("first"));

    // The target appears in a later rebuild. The old request is gone.
    runtime.apply(Message::Late(true)).unwrap();
    assert_eq!(runtime.focused(), Some("first"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("first"));

    // A request that is made when the target is there moves focus.
    runtime.apply(Message::Focus("late")).unwrap();
    assert_eq!(runtime.focused(), Some("late"));
}

#[test]
fn a_focus_request_outside_the_modal_scope_is_dropped() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Modal(true)).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("close"));

    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("close"));
    // The dropped request does not come back when the modal closes.
    runtime.apply(Message::Modal(false)).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_ne!(runtime.focused(), Some("first"));
}

#[test]
fn a_failed_rebuild_drops_the_requests() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.queue().focus("last");
    runtime.queue().reveal("last");
    assert!(runtime.apply(Message::Break(true)).is_err());

    runtime.apply(Message::Break(false)).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
}

/// Focus `draft` and start an IME composition in it.
fn composing_in_draft() -> Runtime<App> {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("draft")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    preedit(&mut runtime, "ka");
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "ka"
    );
    runtime
}

#[test]
fn a_focus_request_waits_for_a_pending_composition_to_be_committed() {
    let mut runtime = composing_in_draft();

    // The rebuild does not move focus, so the composition stays.
    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "ka"
    );
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "ka"
    );

    // The commit reaches the application first. Its rebuild moves focus.
    runtime
        .dispatch(Event::Ime(ImeEvent::Commit("\u{304b}".into())))
        .unwrap();
    assert_eq!(runtime.app().text, "\u{304b}");
    assert_eq!(runtime.focused(), Some("first"));
}

#[test]
fn a_commit_right_after_an_empty_preedit_still_reaches_its_input() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("first")).unwrap();

    // A host clears the preedit and then commits, with no frame between.
    preedit(&mut runtime, "");
    assert_eq!(runtime.focused(), Some("draft"));
    runtime
        .dispatch(Event::Ime(ImeEvent::Commit("\u{304b}".into())))
        .unwrap();
    assert_eq!(runtime.app().text, "\u{304b}");
    assert_eq!(runtime.focused(), Some("first"));
}

#[test]
fn a_composition_cancelled_by_an_empty_preedit_holds_the_request_until_the_next_frame() {
    let mut runtime = composing_in_draft();
    // The user cancels inside the IME. The host sends only an empty preedit.
    preedit(&mut runtime, "");
    assert!(runtime.editor("draft").unwrap().composition().is_some());

    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("first"));
    assert!(runtime.editor("draft").unwrap().composition().is_none());
}

#[test]
fn a_key_after_an_empty_preedit_goes_to_the_requested_focus() {
    let mut runtime = composing_in_draft();
    preedit(&mut runtime, "");
    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    // No frame ran. The key still does not type into the old input.
    runtime.dispatch(Event::Text("x".into())).unwrap();
    assert_eq!(runtime.focused(), Some("first"));
    assert_eq!(runtime.app().text, "");
}

#[test]
fn a_focus_request_is_applied_when_the_user_cancels_the_composition() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("first")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    // A cancelled composition sends no message, so nothing rebuilds. The
    // runtime applies the request right after the event.
    assert!(runtime.dispatch(Event::Ime(ImeEvent::Cancel)).unwrap());
    assert!(runtime.editor("draft").unwrap().composition().is_none());
    assert_eq!(runtime.app().text, "");
    assert_eq!(runtime.focused(), Some("first"));
}

#[test]
fn an_event_during_a_composition_does_not_apply_the_focus_request() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("first")).unwrap();

    preedit(&mut runtime, "kan");
    runtime.dispatch(Event::PointerLeave).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "kan"
    );
}

#[test]
fn the_user_moving_focus_drops_a_waiting_focus_request() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("last")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    // Tab ends the composition and moves focus. The request must not pull
    // focus away from where the user went.
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    let chosen = runtime.focused().map(str::to_owned);
    assert!(chosen.is_some());
    assert_ne!(chosen.as_deref(), Some("draft"));
    assert_ne!(chosen.as_deref(), Some("last"));

    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Nothing).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), chosen.as_deref());
}

#[test]
fn a_pointer_press_drops_a_waiting_focus_request() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("last")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    runtime.render(300., 400., &mut Metrics).unwrap();
    click(&mut runtime, "off");
    assert_eq!(runtime.focused(), Some("off"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Nothing).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("off"));
}

#[test]
fn a_blur_drops_a_waiting_focus_request() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("last")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    // The window loses input focus. The request does not come back later.
    runtime.dispatch(Event::Blur).unwrap();
    assert_eq!(runtime.focused(), None);
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Nothing).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);
}

#[test]
fn a_rebuild_that_takes_the_composing_input_away_keeps_the_waiting_request() {
    for draft in [Draft::Removed, Draft::Disabled] {
        let mut runtime = composing_in_draft();
        runtime.apply(Message::Focus("last")).unwrap();
        assert_eq!(runtime.focused(), Some("draft"));

        // The application takes the input away. The user did not move
        // focus, so the request applies.
        runtime.apply(Message::Draft(draft)).unwrap();
        assert_eq!(runtime.focused(), Some("last"));
        runtime.render(300., 400., &mut Metrics).unwrap();
        assert_eq!(runtime.focused(), Some("last"));
    }
}

#[test]
fn an_activation_drops_a_waiting_focus_request() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("last")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    assert!(runtime.activate("off").unwrap());
    assert_eq!(runtime.focused(), Some("off"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Nothing).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("off"));
}

#[test]
fn a_key_press_after_an_empty_preedit_goes_to_the_requested_focus() {
    let mut runtime = composing_in_draft();
    preedit(&mut runtime, "");
    runtime.apply(Message::Focus("off")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    // The host calls `key` before it dispatches text. The handler of the
    // old focus does not run.
    runtime.key(&press(Key::Enter)).unwrap();
    assert_eq!(runtime.focused(), Some("off"));
    assert!(runtime.app().keys.is_empty());
    assert!(runtime.editor("draft").unwrap().composition().is_none());
    // A key goes to the handler of the new focus.
    assert!(runtime.key(&press(Key::Escape)).unwrap());
    assert_eq!(runtime.app().keys, ["off"]);
}

#[test]
fn a_key_press_goes_to_the_focus_that_was_requested_outside_an_update() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("draft")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();

    // The request waits: no rebuild and no frame ran since.
    runtime.queue().focus("off");
    runtime.key(&press(Key::Enter)).unwrap();
    assert_eq!(runtime.focused(), Some("off"));
    assert!(runtime.app().keys.is_empty());
    assert!(runtime.key(&press(Key::Escape)).unwrap());
    assert_eq!(runtime.app().keys, ["off"]);
}

#[test]
fn a_key_press_during_a_composition_keeps_the_request_waiting() {
    let mut runtime = composing_in_draft();
    runtime.apply(Message::Focus("off")).unwrap();
    assert!(!runtime.key(&press(Key::Enter)).unwrap());
    assert_eq!(runtime.focused(), Some("draft"));
    assert!(runtime.app().keys.is_empty());
    assert_eq!(
        runtime.editor("draft").unwrap().composition().unwrap().text,
        "ka"
    );
}

#[test]
fn a_shortcut_check_settles_a_waiting_focus_request_first() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.queue().focus("first");
    assert!(!runtime.shortcut(&press(Key::Enter)).unwrap());
    assert_eq!(runtime.focused(), Some("first"));
}

#[test]
fn an_activation_wins_over_a_focus_request_that_waits() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    // The request is older than the activation. The rebuild that the
    // activation causes must not move focus to it.
    runtime.queue().focus("last");
    assert!(runtime.activate("off").unwrap());
    assert_eq!(runtime.focused(), Some("off"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Nothing).unwrap();
    assert_eq!(runtime.focused(), Some("off"));
}

#[test]
fn an_accessibility_action_wins_over_a_focus_request_that_waits() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    let off = runtime.dom().by_id("off").unwrap();

    runtime.queue().focus("last");
    let target = runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(off)
        .unwrap();
    assert_eq!(
        runtime.accessibility_activate(&target).unwrap(),
        AccessibilityActivationResult::Activated
    );
    assert_eq!(runtime.focused(), Some("off"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("off"));

    runtime.queue().focus("last");
    let first = runtime.dom().by_id("first").unwrap();
    let target = runtime
        .accessibility_frame()
        .unwrap()
        .focus_target(first)
        .unwrap();
    assert_eq!(
        runtime.accessibility_focus(&target).unwrap(),
        AccessibilityFocusResult::Moved
    );
    assert_eq!(runtime.focused(), Some("first"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Nothing).unwrap();
    assert_eq!(runtime.focused(), Some("first"));
}

#[test]
fn a_request_of_a_key_or_an_activation_names_a_control_of_its_own_rebuild() {
    // The update adds `late` and asks for focus on it.
    let mut runtime = start(App {
        off: Some(Message::LateAndFocus),
        ..App::default()
    });
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert!(runtime.activate("off").unwrap());
    assert_eq!(runtime.focused(), Some("late"));

    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("draft")).unwrap();
    assert!(runtime.key(&press(Key::Escape)).unwrap());
    assert_eq!(runtime.focused(), Some("late"));
}

#[test]
fn a_request_of_a_key_or_an_activation_for_a_missing_target_is_not_kept() {
    // By key: `late` is not in the rebuilt view.
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("draft")).unwrap();
    assert!(runtime.key(&press(Key::Tab)).unwrap());
    assert_eq!(runtime.focused(), Some("draft"));
    runtime.apply(Message::Late(true)).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));

    // By activation.
    let mut runtime = start(App {
        off: Some(Message::Focus("late")),
        ..App::default()
    });
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert!(runtime.activate("off").unwrap());
    assert_eq!(runtime.focused(), Some("off"));
    runtime.apply(Message::Late(true)).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("off"));

    // A request that waits when the key arrives is settled by that key.
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.queue().focus("late");
    assert!(!runtime.key(&press(Key::Home)).unwrap());
    runtime.apply(Message::Late(true)).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);
}

#[test]
fn a_request_from_the_wake_hook_is_applied_by_the_rebuild_of_that_wake() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime
        .apply(Message::OnWake(Request::Focus("first")))
        .unwrap();
    assert_eq!(runtime.focused(), None);
    runtime.wake().unwrap();
    assert_eq!(runtime.focused(), Some("first"));

    // A reveal request of the hook runs in the next frame.
    runtime
        .apply(Message::OnWake(Request::Reveal("last")))
        .unwrap();
    runtime.wake().unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(fully_inside(&runtime, "last", "inner"));
    assert_eq!(runtime.focused(), Some("first"));
}

#[test]
fn a_request_from_the_viewport_hook_runs_in_the_frame_of_that_change() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime
        .apply(Message::OnViewport(Request::Focus("last")))
        .unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);
    // The hook does not ask for a rebuild. The frame applies the request.
    runtime.render(320., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("last"));
    assert!(fully_inside(&runtime, "last", "inner"));

    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime
        .apply(Message::OnViewport(Request::Reveal("last")))
        .unwrap();
    runtime.render(320., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);
    assert!(fully_inside(&runtime, "last", "inner"));
    assert_eq!(scroll_y(&runtime, "root"), 0.);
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
}

#[test]
fn a_reveal_request_scrolls_the_nearest_ancestor_without_moving_focus() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("draft")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
    assert_eq!(scroll_y(&runtime, "root"), 0.);

    runtime.apply(Message::Reveal("last")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert!(scroll_y(&runtime, "inner") > 0.);
    assert!(fully_inside(&runtime, "last", "inner"));
    assert_eq!(scroll_y(&runtime, "root"), 0.);

    // The request ran once. A later scroll stays.
    runtime.queue().scroll_to("inner", ScrollTarget::Top);
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
}

#[test]
fn a_reveal_request_can_scroll_every_ancestor() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::RevealAll("last")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), None);
    assert!(scroll_y(&runtime, "inner") > 0.);
    assert!(scroll_y(&runtime, "root") > 0.);
    assert!(fully_inside(&runtime, "last", "inner"));
    assert!(fully_inside(&runtime, "last", "root"));
}

#[test]
fn a_reveal_request_skips_a_clipped_ancestor_that_cannot_scroll() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(!fully_inside(&runtime, "carded", "root"));

    // `card` clips and has an ID, but its content fits. The root scrolls.
    runtime.apply(Message::Reveal("carded")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "card"), 0.);
    assert!(scroll_y(&runtime, "root") > 0.);
    assert!(fully_inside(&runtime, "carded", "root"));
}

#[test]
fn a_reveal_request_skips_an_ancestor_that_cannot_scroll_towards_the_target() {
    let mut runtime = start(App {
        row: true,
        ..App::default()
    });
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(!fully_inside(&runtime, "row-first", "root"));

    // The row overflows sideways only, and it shows `row-first`. The page
    // scrolls down to the row.
    runtime.apply(Message::Reveal("row-first")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_x(&runtime, "row"), 0.);
    assert!(scroll_y(&runtime, "root") > 0.);
    assert!(fully_inside(&runtime, "row-first", "root"));

    // `row-last` is out of view sideways. The row is the nearest ancestor
    // that can scroll towards it, and the search stops there.
    let mut runtime = start(App {
        row: true,
        ..App::default()
    });
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Reveal("row-last")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(scroll_x(&runtime, "row") > 0.);
    assert_eq!(scroll_y(&runtime, "root"), 0.);
}

#[test]
fn a_reveal_request_skips_an_ancestor_that_it_would_move_by_less_than_the_tolerance() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    // `inner` hides a quarter of a pixel of `mid`. The fold of the root
    // hides `mid` too.
    runtime
        .queue()
        .scroll_to("inner", ScrollTarget::Offset { x: 0., y: 79.75 });
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 79.75);
    assert!(!fully_inside(&runtime, "mid", "root"));

    // The reveal would move `inner` by a quarter of a pixel. That is inside
    // the tolerance, so `inner` is skipped and the root scrolls.
    runtime.apply(Message::Reveal("mid")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 79.75);
    assert!(scroll_y(&runtime, "root") > 0.);
    assert!(fully_inside(&runtime, "mid", "root"));
}

#[test]
fn a_frame_that_fails_drops_the_reveal_requests() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Reveal("last")).unwrap();
    assert!(runtime.render(300., 0., &mut Metrics).is_err());

    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
}

#[test]
fn a_reveal_request_for_a_missing_or_out_of_scope_target_is_dropped() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::RevealAll("missing")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);

    runtime.apply(Message::Modal(true)).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::RevealAll("last")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
    assert_eq!(scroll_y(&runtime, "root"), 0.);
}

#[test]
fn a_reveal_request_stops_at_the_edge_of_the_modal_scope() {
    let mut runtime = start(App {
        modal_in_flow: true,
        ..App::default()
    });
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Modal(true)).unwrap();
    // The dialog is below the fold. The reveal of its focus scrolls the root.
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("close"));
    let root = scroll_y(&runtime, "root");
    assert!(root > 0.);
    assert_eq!(scroll_y(&runtime, "dialog"), 0.);

    // `deep` needs the root to scroll further. The root is outside the
    // modal scope, so only the dialog scrolls.
    runtime.apply(Message::RevealAll("deep")).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(scroll_y(&runtime, "dialog") > 0.);
    assert!(fully_inside(&runtime, "deep", "dialog"));
    assert_eq!(scroll_y(&runtime, "root"), root);
    assert!(!fully_inside(&runtime, "deep", "root"));
}

#[test]
fn a_reveal_request_runs_after_the_reveal_of_a_requested_focus() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    // `inner` cannot show `first` and `last` at once.
    runtime
        .apply(Message::FocusAndReveal("first", "last"))
        .unwrap();
    assert_eq!(runtime.focused(), Some("first"));
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("first"));
    assert!(fully_inside(&runtime, "last", "inner"));
    assert!(!fully_inside(&runtime, "first", "inner"));

    // The focus was revealed in that frame. The next frame does not undo
    // the reveal request.
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(fully_inside(&runtime, "last", "inner"));
}

#[test]
fn a_focus_request_and_a_reveal_request_for_the_same_target_both_run() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(!fully_inside(&runtime, "last", "inner"));
    runtime
        .apply(Message::FocusAndReveal("last", "last"))
        .unwrap();
    assert_eq!(runtime.focused(), Some("last"));
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("last"));
    assert!(fully_inside(&runtime, "last", "inner"));
    assert!(fully_inside(&runtime, "last", "root"));
}

#[test]
fn a_scroll_to_of_the_same_frame_sets_the_final_position() {
    // The reveal runs first. The order of the two calls does not matter.
    for reveal_first in [true, false] {
        let mut runtime = start(App::default());
        runtime.render(300., 200., &mut Metrics).unwrap();
        if reveal_first {
            runtime.apply(Message::Reveal("last")).unwrap();
        }
        runtime.queue().scroll_to("inner", ScrollTarget::Top);
        if !reveal_first {
            runtime.apply(Message::Reveal("last")).unwrap();
        }
        runtime.render(300., 200., &mut Metrics).unwrap();
        assert_eq!(scroll_y(&runtime, "inner"), 0., "{reveal_first}");
        assert!(!fully_inside(&runtime, "last", "inner"));

        // The reveal request did not wait for a later frame.
        runtime.render(300., 200., &mut Metrics).unwrap();
        assert_eq!(scroll_y(&runtime, "inner"), 0., "{reveal_first}");
    }
}

#[test]
fn a_reveal_request_and_a_scroll_to_for_another_scroller_both_run() {
    let mut runtime = start(App::default());
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.apply(Message::Reveal("last")).unwrap();
    runtime.queue().scroll_to("root", ScrollTarget::Bottom);
    runtime.render(300., 200., &mut Metrics).unwrap();
    assert!(fully_inside(&runtime, "last", "inner"));
    assert!(scroll_y(&runtime, "root") > 0.);
}

/// `inner` scrolls with the keyboard and has focus.
fn scrolling_inner(session: Option<KeyboardScrollSession>) -> Runtime<App> {
    let mut runtime = start(App {
        scroller: true,
        session,
        ..App::default()
    });
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.activate("inner").unwrap();
    assert_eq!(runtime.focused(), Some("inner"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
    runtime
}

/// The offset of `inner` after a reveal of `mid` alone.
fn revealed_mid() -> f32 {
    let mut runtime = scrolling_inner(None);
    runtime.apply(Message::Reveal("mid")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    let revealed = scroll_y(&runtime, "inner");
    assert!(revealed > 0. && revealed < 90.);
    revealed
}

#[test]
fn a_pending_scroll_key_starts_from_the_revealed_offset() {
    let mut runtime = scrolling_inner(None);
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.apply(Message::Reveal("mid")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    // A page of `inner` is 90 pixels.
    assert_eq!(scroll_y(&runtime, "inner"), revealed_mid() + 90.);
}

#[test]
fn a_page_request_starts_from_the_revealed_offset() {
    let mut runtime = scrolling_inner(Some(KeyboardScrollSession::new()));
    runtime.apply(Message::RevealAndPage("mid")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), revealed_mid() + 90.);
}

#[test]
fn a_focus_request_drops_the_pending_scroll_key_of_the_old_focus() {
    // In an update: the rebuild moves focus.
    let mut runtime = scrolling_inner(None);
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.apply(Message::Focus("draft")).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(scroll_y(&runtime, "inner"), 0.);

    // Outside an update: the frame moves focus before it scrolls.
    let mut runtime = scrolling_inner(None);
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.queue().focus("draft");
    runtime.render(300., 400., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("draft"));
    assert_eq!(scroll_y(&runtime, "inner"), 0.);
}

#[test]
fn viewport_focus_runs_just_before_each_viewport_change() {
    let mut runtime = start(App::default());
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.apply(Message::Focus("first")).unwrap();
    runtime.render(300., 400., &mut Metrics).unwrap();
    runtime.render(500., 400., &mut Metrics).unwrap();
    assert_eq!(
        runtime.app().viewport_log,
        ["focus:-", "viewport:300", "focus:first", "viewport:500"]
    );
}
