//! Focus and reveal requests that an application makes through its `Queue`.
use std::{cell::RefCell, rc::Rc};
use surface::{Insets, Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    Application, EditKey, Event, FocusNavigation, ImeEvent, KeyboardScrollSession, Queue, Runtime,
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
    Nothing,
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
    text: String,
    viewport_log: Vec<String>,
}

impl App {
    fn queue(&self) -> Queue<Message> {
        self.queue.borrow().clone().expect("queue")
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
            Message::Nothing => {}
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
