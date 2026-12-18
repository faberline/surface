use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use surface::{AdjustableValue, Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    AccessibilityActivationResult, AccessibilityAdjustment, AccessibilityAdjustmentResult,
    AccessibilityScrollDirection, AccessibilityScrollResult, AnimationFrame, AnimationUpdate,
    AppError, Application, EditKey, Event, KeyboardScrollSession, Queue, Runtime, ScrollPage, View,
};

const LOG: &str = "log";
const PANEL: &str = "panel";
const DRAFT: &str = "draft";
const MORE: &str = "more";
const OUTER: &str = "outer";
const LEVEL: &str = "level";

#[derive(Clone)]
enum Message {
    Text(String),
    Page(ScrollPage),
    NewSession,
    Rows(usize),
    Poke,
    Level(f64),
    SetOwner(Owner),
    Modal(bool),
    Break(bool),
}

/// Which view takes the scroll keys.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Owner {
    /// The log scrolls itself with `keyboard_scroll`.
    Log,
    /// The panel around the log uses `keyboard_scroll_target`.
    Panel,
    /// The log can take focus but has no keyboard scrolling.
    None,
}

struct App {
    owner: Owner,
    session: Option<KeyboardScrollSession>,
    rows: usize,
    stick: bool,
    /// Give the log and the panel stable IDs, and the owner a tab index.
    identified: bool,
    text: String,
    poke: u32,
    level: f64,
    /// Show a modal dialog over the app.
    modal: bool,
    /// Give two nodes the same ID, so that the view cannot be built.
    broken: bool,
    /// Rebuild the view in every animation frame, as a streaming app does.
    animate: bool,
    /// Put the app in an outer keyboard scroller that is 120 px high.
    outer: bool,
    /// Offer page scrolling, a button and an adjustable value to assistive
    /// technology.
    assistive: bool,
    views: Cell<u32>,
    queue: Rc<RefCell<Option<Queue<Message>>>>,
}

impl App {
    fn new(owner: Owner) -> Self {
        Self {
            owner,
            session: None,
            rows: 30,
            stick: false,
            identified: true,
            text: "Draft".into(),
            poke: 0,
            level: 5.,
            modal: false,
            broken: false,
            animate: false,
            outer: false,
            assistive: false,
            views: Cell::new(0),
            queue: Rc::default(),
        }
    }

    fn with_session(owner: Owner) -> Self {
        Self {
            session: Some(KeyboardScrollSession::new()),
            ..Self::new(owner)
        }
    }

    fn owner_id(&self) -> &'static str {
        if self.owner == Owner::Panel {
            PANEL
        } else {
            LOG
        }
    }
}

fn block(height: f32) -> View<Message> {
    View::new(Node::new(Role::Group, "").styled(Style::column().height(Length::Px(height))))
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Text(text) => self.text = text,
            Message::Page(page) => {
                let session = self.session.as_ref().expect("app has a session");
                self.queue.borrow().as_ref().expect("queue").scroll_page(
                    self.owner_id(),
                    LOG,
                    session,
                    page,
                );
            }
            Message::NewSession => self.session = Some(KeyboardScrollSession::new()),
            Message::Rows(rows) => self.rows = rows,
            Message::Poke => self.poke += 1,
            Message::Level(level) => self.level = level,
            Message::SetOwner(owner) => self.owner = owner,
            Message::Modal(open) => self.modal = open,
            Message::Break(broken) => self.broken = broken,
        }
    }

    fn animation_frame(&mut self, _: AnimationFrame<'_>) -> AnimationUpdate {
        AnimationUpdate {
            rebuild: self.animate,
            request_next: self.animate,
        }
    }

    fn view(&self) -> View<Message> {
        self.views.set(self.views.get() + 1);
        let mut log = Node::new(Role::List, "Log").styled(
            Style::column()
                .width(Length::Px(100.))
                .height(Length::Px(100.))
                .clip(true),
        );
        if self.identified {
            log = log.id(LOG);
        }
        if self.owner != Owner::Panel && self.identified {
            log = log.tab_index(0);
        }
        let mut log = View::new(log)
            .stick_to_bottom(self.stick)
            .children((0..self.rows).map(|_| block(20.)));
        if self.owner == Owner::Log {
            log = log.keyboard_scroll(true);
        }
        if self.assistive {
            log = log.accessibility_scroll_pages();
        }
        if let Some(session) = &self.session {
            log = log.keyboard_scroll_session(session.clone());
        }

        let mut panel = Node::new(Role::Group, "Panel").styled(Style::column());
        if self.identified {
            panel = panel.id(PANEL);
        }
        if self.owner == Owner::Panel && self.identified {
            panel = panel.tab_index(0);
        }
        let mut panel = View::new(panel).children([block(20.), log]);
        if self.owner == Owner::Panel {
            panel = panel.keyboard_scroll_target(LOG);
            if let Some(session) = &self.session {
                panel = panel.keyboard_scroll_session(session.clone());
            }
        }

        let draft = View::new(
            Node::new(Role::TextInput, "Draft")
                .id(DRAFT)
                .text(&self.text)
                .styled(Style::column().height(Length::Px(30.))),
        )
        .on_input(Message::Text);
        let more = self.assistive.then(|| {
            View::new(
                Node::new(Role::Button, "More")
                    .id(MORE)
                    .styled(Style::column().height(Length::Px(20.))),
            )
            .on_press(Message::Poke)
            .accessible_activation()
        });
        let level = self.assistive.then(|| {
            View::new(
                Node::new(Role::Group, "Level")
                    .id(LEVEL)
                    .adjustable(AdjustableValue {
                        min: 0.,
                        max: 10.,
                        step: 1.,
                        value: Some(self.level),
                        value_text: None,
                    })
                    .styled(Style::column().height(Length::Px(20.))),
            )
            .on_value(Message::Level)
        });
        let twin = self
            .broken
            .then(|| View::new(Node::new(Role::Group, "Twin").id(DRAFT)));
        let modal = self.modal.then(|| {
            View::new(
                Node::new(Role::Dialog, "Modal")
                    .id("modal")
                    .styled(Style::default().fixed(Default::default())),
            )
            .modal(Message::Modal(false))
        });
        let content = [draft, panel]
            .into_iter()
            .chain(more)
            .chain(level)
            .chain(twin);
        let root = View::new(
            Node::new(Role::Window, "App")
                .id("root")
                .styled(Style::column()),
        );
        if self.outer {
            let outer = View::new(
                Node::new(Role::Group, "Outer")
                    .id(OUTER)
                    .tab_index(0)
                    .styled(Style::column().height(Length::Px(120.)).clip(true)),
            )
            .keyboard_scroll(true)
            .children(content);
            root.children(std::iter::once(outer).chain(modal))
        } else {
            root.children(content.chain(modal))
        }
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size / 2., size)
    }
}

fn start(app: App) -> Runtime<App> {
    let slot = app.queue.clone();
    let mut runtime = Runtime::new(app).unwrap();
    *slot.borrow_mut() = Some(runtime.queue());
    render(&mut runtime);
    runtime
}

fn render(runtime: &mut Runtime<App>) {
    runtime.render(300., 400., &mut Metrics).unwrap();
}

fn focus(runtime: &mut Runtime<App>, id: &str) {
    runtime.activate(id).unwrap();
    assert_eq!(runtime.focused(), Some(id));
    render(runtime);
}

/// Send one key as a host does. Returns whether the runtime took it.
fn key(runtime: &mut Runtime<App>, key: EditKey) -> bool {
    runtime
        .dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false,
        })
        .unwrap()
}

/// Send one key and render the frame that applies it.
fn press(runtime: &mut Runtime<App>, edit: EditKey) -> f32 {
    assert!(key(runtime, edit));
    render(runtime);
    offset(runtime, LOG)
}

fn offset(runtime: &Runtime<App>, id: &str) -> f32 {
    let node = runtime.dom().by_id(id).unwrap();
    runtime.dom().get(node).unwrap().style().scroll_y
}

fn caret(runtime: &Runtime<App>) -> usize {
    runtime.snapshot().text_inputs[DRAFT].selection_cursor
}

#[test]
fn page_keys_move_by_one_visible_page_and_clamp() {
    // 30 rows of 20 px in a 100 px viewport: the largest offset is 500.
    let mut runtime = start(App::new(Owner::Log));
    focus(&mut runtime, LOG);
    assert_eq!(press(&mut runtime, EditKey::PageDown), 100.);
    assert_eq!(press(&mut runtime, EditKey::PageDown), 200.);
    assert_eq!(press(&mut runtime, EditKey::PageUp), 100.);
    assert_eq!(press(&mut runtime, EditKey::PageUp), 0.);
    assert_eq!(press(&mut runtime, EditKey::PageUp), 0.);
    for _ in 0..4 {
        press(&mut runtime, EditKey::PageDown);
    }
    assert_eq!(offset(&runtime, LOG), 400.);
    assert_eq!(press(&mut runtime, EditKey::PageDown), 500.);
    assert_eq!(press(&mut runtime, EditKey::PageDown), 500.);
    assert_eq!(runtime.scroll_metrics(LOG).unwrap().offset, (0., 500.));
}

#[test]
fn a_page_is_the_visible_part_of_the_viewport() {
    // The log starts at y = 50. A 110 px window shows 60 px of it.
    let mut runtime = start(App::new(Owner::Log));
    runtime.activate(LOG).unwrap();
    runtime.render(300., 110., &mut Metrics).unwrap();
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.render(300., 110., &mut Metrics).unwrap();
    assert_eq!(offset(&runtime, LOG), 60.);
    assert!(key(&mut runtime, EditKey::PageUp));
    runtime.render(300., 110., &mut Metrics).unwrap();
    assert_eq!(offset(&runtime, LOG), 0.);
}

#[test]
fn several_keys_before_one_frame_run_in_order() {
    let mut runtime = start(App::new(Owner::Log));
    focus(&mut runtime, LOG);
    assert!(key(&mut runtime, EditKey::PageDown));
    assert!(key(&mut runtime, EditKey::PageDown));
    assert!(key(&mut runtime, EditKey::Up));
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 160.);
}

#[test]
fn home_end_and_arrow_keys_scroll() {
    let mut runtime = start(App::new(Owner::Log));
    focus(&mut runtime, LOG);
    assert_eq!(press(&mut runtime, EditKey::End), 500.);
    assert_eq!(press(&mut runtime, EditKey::Up), 460.);
    assert_eq!(press(&mut runtime, EditKey::Down), 500.);
    assert_eq!(press(&mut runtime, EditKey::Down), 500.);
    assert_eq!(press(&mut runtime, EditKey::Home), 0.);
    assert_eq!(press(&mut runtime, EditKey::Up), 0.);
    assert_eq!(press(&mut runtime, EditKey::Down), 40.);
}

#[test]
fn modified_keys_are_not_scroll_keys() {
    let mut runtime = start(App::new(Owner::Log));
    focus(&mut runtime, LOG);
    for (extend, by_word) in [(true, false), (false, true)] {
        runtime
            .dispatch(Event::Edit {
                key: EditKey::End,
                extend,
                by_word,
            })
            .unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 0.);
    }
    assert!(!key(&mut runtime, EditKey::Left));
}

#[test]
fn end_resumes_following_on_a_sticky_container() {
    let mut app = App::new(Owner::Log);
    app.stick = true;
    let mut runtime = start(app);
    focus(&mut runtime, LOG);
    assert!(runtime.scroll_metrics(LOG).unwrap().stuck);
    assert_eq!(press(&mut runtime, EditKey::PageUp), 400.);
    assert!(!runtime.scroll_metrics(LOG).unwrap().stuck);
    runtime.apply(Message::Rows(40)).unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 400.);
    assert_eq!(press(&mut runtime, EditKey::End), 700.);
    assert!(runtime.scroll_metrics(LOG).unwrap().stuck);
    runtime.apply(Message::Rows(50)).unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 900.);
}

#[test]
fn a_target_takes_the_keys_of_its_focused_owner() {
    let mut runtime = start(App::new(Owner::Panel));
    // The target is not focused, so the keys do nothing yet.
    focus(&mut runtime, DRAFT);
    key(&mut runtime, EditKey::PageDown);
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 0.);

    focus(&mut runtime, PANEL);
    assert_eq!(press(&mut runtime, EditKey::PageDown), 100.);
    assert_eq!(press(&mut runtime, EditKey::End), 500.);
    assert_eq!(press(&mut runtime, EditKey::PageUp), 400.);
    assert_eq!(press(&mut runtime, EditKey::Home), 0.);
    assert_eq!(offset(&runtime, PANEL), 0.);
    assert_eq!(runtime.focused(), Some(PANEL));
}

#[test]
fn a_target_without_overflow_leaves_the_keys_alone() {
    let mut app = App::new(Owner::Panel);
    app.rows = 3;
    let mut runtime = start(app);
    focus(&mut runtime, PANEL);
    assert!(!key(&mut runtime, EditKey::PageDown));
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 0.);
}

#[test]
fn a_key_is_dropped_when_focus_moves_before_the_frame() {
    let mut runtime = start(App::new(Owner::Log));
    focus(&mut runtime, LOG);
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.activate(DRAFT).unwrap();
    runtime.activate(LOG).unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 0.);
}

#[test]
fn a_session_keeps_pending_keys_across_a_rebuild() {
    let mut runtime = start(App::with_session(Owner::Log));
    focus(&mut runtime, LOG);
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.apply(Message::Poke).unwrap();
    // The rebuild discarded the layout. The session still takes the key.
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.wake().unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 200.);
}

#[test]
fn a_key_without_a_session_survives_a_rebuild() {
    for owner in [Owner::Log, Owner::Panel] {
        let mut runtime = start(App::new(owner));
        let id = runtime.app().owner_id();
        focus(&mut runtime, id);
        assert!(key(&mut runtime, EditKey::PageDown));
        runtime.apply(Message::Poke).unwrap();
        // The rebuild discarded the layout. The last rendered frame shows
        // that the log can scroll, so the scroller still takes the key.
        assert!(key(&mut runtime, EditKey::PageDown), "{owner:?}");
        runtime.apply(Message::Poke).unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 200., "{owner:?}");
    }
}

#[test]
fn a_key_scrolls_while_every_animation_frame_rebuilds() {
    for session in [false, true] {
        let mut app = App::new(Owner::Log);
        app.animate = true;
        if session {
            app.session = Some(KeyboardScrollSession::new());
        }
        let mut runtime = start(app);
        focus(&mut runtime, LOG);
        for expected in [100., 200., 300.] {
            let views = runtime.app().views.get();
            assert!(key(&mut runtime, EditKey::PageDown));
            render(&mut runtime);
            assert!(
                runtime.app().views.get() > views,
                "the frame rebuilt the view"
            );
            assert_eq!(offset(&runtime, LOG), expected, "session: {session}");
        }
    }
}

#[test]
fn a_key_without_a_session_ends_when_its_scroller_leaves_the_view() {
    let mut runtime = start(App::new(Owner::Log));
    focus(&mut runtime, LOG);
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.apply(Message::SetOwner(Owner::None)).unwrap();
    runtime.apply(Message::SetOwner(Owner::Log)).unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 0.);
    assert_eq!(press(&mut runtime, EditKey::PageDown), 100.);
}

#[test]
fn a_modal_drops_a_pending_key() {
    for session in [false, true] {
        let mut app = App::new(Owner::Log);
        if session {
            app.session = Some(KeyboardScrollSession::new());
        }
        let mut runtime = start(app);
        focus(&mut runtime, LOG);
        assert!(key(&mut runtime, EditKey::PageDown));
        runtime.apply(Message::Modal(true)).unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 0., "session: {session}");
        // The key does not come back when the modal closes.
        runtime.apply(Message::Modal(false)).unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 0., "session: {session}");
    }
}

#[test]
fn a_failed_rebuild_drops_a_pending_key() {
    for session in [false, true] {
        let mut app = App::new(Owner::Log);
        if session {
            app.session = Some(KeyboardScrollSession::new());
        }
        let mut runtime = start(app);
        focus(&mut runtime, LOG);
        assert!(key(&mut runtime, EditKey::PageDown));
        assert!(runtime.apply(Message::Break(true)).is_err());
        runtime.apply(Message::Break(false)).unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 0., "session: {session}");
        assert_eq!(runtime.focused(), Some(LOG));
        assert_eq!(press(&mut runtime, EditKey::PageDown), 100.);
    }
}

#[test]
fn content_that_fits_leaves_the_keys_alone() {
    for session in [false, true] {
        let mut app = App::new(Owner::Log);
        app.rows = 3;
        if session {
            app.session = Some(KeyboardScrollSession::new());
        }
        let mut runtime = start(app);
        focus(&mut runtime, LOG);
        for edit in [
            EditKey::Up,
            EditKey::Down,
            EditKey::PageUp,
            EditKey::PageDown,
            EditKey::Home,
            EditKey::End,
        ] {
            assert!(!key(&mut runtime, edit), "session: {session}");
        }
        // The same holds after a rebuild, before the next layout.
        runtime.apply(Message::Poke).unwrap();
        assert!(!key(&mut runtime, EditKey::PageDown), "session: {session}");
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 0.);
    }
}

#[test]
fn a_scroller_at_its_end_still_takes_the_keys() {
    for (owner, session) in [
        (Owner::Log, false),
        (Owner::Log, true),
        (Owner::Panel, false),
        (Owner::Panel, true),
    ] {
        let mut app = App::new(owner);
        if session {
            app.session = Some(KeyboardScrollSession::new());
        }
        let mut runtime = start(app);
        let id = runtime.app().owner_id();
        focus(&mut runtime, id);
        assert_eq!(
            press(&mut runtime, EditKey::PageUp),
            0.,
            "{owner:?} {session}"
        );
        assert_eq!(press(&mut runtime, EditKey::End), 500.);
        assert_eq!(
            press(&mut runtime, EditKey::PageDown),
            500.,
            "{owner:?} {session}"
        );
        assert_eq!(
            press(&mut runtime, EditKey::Down),
            500.,
            "{owner:?} {session}"
        );
        assert_eq!(runtime.focused(), Some(id));
    }
}

#[test]
fn a_nested_scroller_does_not_pass_its_keys_to_the_outer_one() {
    let mut app = App::new(Owner::Log);
    app.outer = true;
    let mut runtime = start(app);
    // The outer scroller works by itself.
    focus(&mut runtime, OUTER);
    assert!(key(&mut runtime, EditKey::PageDown));
    render(&mut runtime);
    assert!(offset(&runtime, OUTER) > 0.);
    assert!(key(&mut runtime, EditKey::Home));
    render(&mut runtime);
    assert_eq!(offset(&runtime, OUTER), 0.);

    // The focused inner scroller takes the keys, also at its end.
    focus(&mut runtime, LOG);
    let outer = offset(&runtime, OUTER);
    assert_eq!(press(&mut runtime, EditKey::End), 500.);
    assert_eq!(press(&mut runtime, EditKey::PageDown), 500.);
    assert_eq!(offset(&runtime, OUTER), outer);
    assert_eq!(runtime.focused(), Some(LOG));
}

#[test]
fn a_nested_scroller_that_fits_does_not_scroll_the_outer_one() {
    let mut app = App::new(Owner::Log);
    app.outer = true;
    app.rows = 3;
    let mut runtime = start(app);
    focus(&mut runtime, LOG);
    let outer = offset(&runtime, OUTER);
    assert!(!key(&mut runtime, EditKey::PageDown));
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 0.);
    assert_eq!(offset(&runtime, OUTER), outer);
}

#[test]
fn a_pending_key_does_not_reject_assistive_actions() {
    let mut app = App::new(Owner::Log);
    app.assistive = true;
    let mut runtime = start(app);
    focus(&mut runtime, LOG);
    let log = runtime.dom().by_id(LOG).unwrap();
    let page = runtime
        .accessibility_frame()
        .unwrap()
        .scroll_page_target(log, AccessibilityScrollDirection::Down)
        .unwrap();
    assert!(key(&mut runtime, EditKey::PageDown));
    assert_eq!(
        runtime.accessibility_scroll_page(&page).unwrap(),
        AccessibilityScrollResult::Scheduled
    );
    render(&mut runtime);
    // The page of the assistive technology and the key both ran.
    assert_eq!(offset(&runtime, LOG), 200.);

    let more = runtime.dom().by_id(MORE).unwrap();
    let button = runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(more)
        .unwrap();
    assert!(key(&mut runtime, EditKey::PageDown));
    assert_eq!(
        runtime.accessibility_activate(&button).unwrap(),
        AccessibilityActivationResult::Activated
    );
    assert_eq!(runtime.app().poke, 1);
    // The activation moved focus to the button. That drops the key.
    assert_eq!(runtime.focused(), Some(MORE));
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 200.);

    focus(&mut runtime, LOG);
    let level = runtime.dom().by_id(LEVEL).unwrap();
    let value = runtime
        .accessibility_frame()
        .unwrap()
        .adjustment_target(level)
        .unwrap();
    assert!(key(&mut runtime, EditKey::PageDown));
    assert_eq!(
        runtime
            .accessibility_adjust(&value, AccessibilityAdjustment::Increment)
            .unwrap(),
        AccessibilityAdjustmentResult::Adjusted
    );
    assert_eq!(runtime.app().level, 6.);
    // The adjustment keeps focus, so the key still scrolls.
    assert_eq!(runtime.focused(), Some(LOG));
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 300.);
}

#[test]
fn a_new_session_drops_pending_keys() {
    let mut runtime = start(App::with_session(Owner::Panel));
    focus(&mut runtime, PANEL);
    assert!(key(&mut runtime, EditKey::PageDown));
    runtime.apply(Message::NewSession).unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 0.);
    assert_eq!(press(&mut runtime, EditKey::PageDown), 100.);
}

#[test]
fn update_can_queue_pages_without_focus() {
    for owner in [Owner::Log, Owner::Panel] {
        let mut runtime = start(App::with_session(owner));
        runtime.apply(Message::Page(ScrollPage::PageDown)).unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 100.);
        runtime.apply(Message::Page(ScrollPage::Latest)).unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 500.);
        runtime.apply(Message::Page(ScrollPage::PageDown)).unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 500.);
        runtime.apply(Message::Page(ScrollPage::PageUp)).unwrap();
        runtime.apply(Message::Page(ScrollPage::PageUp)).unwrap();
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 300.);
        assert_eq!(runtime.focused(), None);
    }
}

#[test]
fn an_idle_queue_can_request_a_page() {
    let mut runtime = start(App::with_session(Owner::Log));
    let session = runtime.app().session.clone().unwrap();
    let queue = runtime.queue();
    queue.scroll_page(LOG, LOG, &session, ScrollPage::PageDown);
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 100.);
    // A clone is the same session.
    queue.scroll_page(LOG, LOG, &session.clone(), ScrollPage::PageDown);
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 200.);
}

#[test]
fn a_queued_page_needs_the_session_of_the_view() {
    let mut runtime = start(App::with_session(Owner::Panel));
    let queue = runtime.queue();
    let session = runtime.app().session.clone().unwrap();
    queue.scroll_page(
        PANEL,
        LOG,
        &KeyboardScrollSession::new(),
        ScrollPage::Latest,
    );
    queue.scroll_page(LOG, LOG, &session, ScrollPage::Latest);
    queue.scroll_page(PANEL, PANEL, &session, ScrollPage::Latest);
    queue.scroll_page(PANEL, "missing", &session, ScrollPage::Latest);
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 0.);
    assert_ne!(session, KeyboardScrollSession::new());
    assert_ne!(KeyboardScrollSession::default(), session);
}

#[test]
fn a_session_that_changes_between_rebuilds_drops_a_queued_page() {
    let mut runtime = start(App::with_session(Owner::Panel));
    // The page survives a rebuild that keeps the session.
    runtime.apply(Message::Page(ScrollPage::PageDown)).unwrap();
    runtime.apply(Message::Poke).unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 100.);

    // The same IDs with a new session are a new scroller.
    runtime.apply(Message::Page(ScrollPage::PageDown)).unwrap();
    runtime.apply(Message::NewSession).unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 100.);

    // The old session no longer scrolls the view. The new one does.
    let old = runtime.app().session.clone().unwrap();
    runtime.apply(Message::NewSession).unwrap();
    runtime
        .queue()
        .scroll_page(PANEL, LOG, &old, ScrollPage::Latest);
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 100.);
    runtime.apply(Message::Page(ScrollPage::Latest)).unwrap();
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 500.);
}

#[test]
fn an_app_without_keyboard_scroll_is_unchanged() {
    let mut runtime = start(App::new(Owner::None));
    focus(&mut runtime, LOG);
    for edit in [
        EditKey::PageDown,
        EditKey::PageUp,
        EditKey::End,
        EditKey::Home,
        EditKey::Down,
        EditKey::Up,
    ] {
        assert!(!key(&mut runtime, edit));
        render(&mut runtime);
        assert_eq!(offset(&runtime, LOG), 0.);
        assert_eq!(runtime.focused(), Some(LOG));
    }
}

#[test]
fn a_text_input_keeps_its_keys_beside_a_keyboard_scroller() {
    let mut runtime = start(App::with_session(Owner::Log));
    focus(&mut runtime, DRAFT);
    assert_eq!(caret(&runtime), 5);
    assert!(key(&mut runtime, EditKey::Home));
    assert_eq!(caret(&runtime), 0);
    assert!(key(&mut runtime, EditKey::End));
    assert_eq!(caret(&runtime), 5);
    key(&mut runtime, EditKey::PageDown);
    key(&mut runtime, EditKey::PageUp);
    render(&mut runtime);
    assert_eq!(offset(&runtime, LOG), 0.);
    assert_eq!(runtime.app().text, "Draft");
}

#[test]
fn keyboard_scroll_without_an_id_is_an_error() {
    // Without the new methods the same views need no ID.
    let mut plain = App::new(Owner::None);
    plain.identified = false;
    assert!(Runtime::new(plain).is_ok());
    for (owner, session) in [
        (Owner::Log, false),
        (Owner::Panel, false),
        (Owner::None, true),
    ] {
        let mut app = App::new(owner);
        app.identified = false;
        if session {
            app.session = Some(KeyboardScrollSession::new());
        }
        assert!(matches!(Runtime::new(app), Err(AppError::MissingId(_))));
    }
}

#[test]
fn a_failed_frame_invalidates_presented_sessions_but_retries_plain_scroll_keys() {
    for (app, expected) in [
        (App::new(Owner::Panel), 100.),
        (App::with_session(Owner::Panel), 0.),
    ] {
        let mut rt = start(app);
        focus(&mut rt, PANEL);
        assert!(key(&mut rt, EditKey::PageDown));
        if let Some(session) = rt.app().session.as_ref() {
            rt.queue()
                .scroll_page(PANEL, LOG, session, ScrollPage::Latest);
        }
        assert!(rt.render(f32::NAN, 400., &mut Metrics).is_err());
        assert_eq!(offset(&rt, LOG), 0.);
        assert_eq!(rt.focused(), Some(PANEL));
        render(&mut rt);
        assert_eq!(offset(&rt, LOG), expected);
        assert_eq!(press(&mut rt, EditKey::PageDown), expected + 100.);
    }
}

#[test]
fn a_manual_position_takes_precedence_over_following_before_the_next_key() {
    use surface_app::ScrollTarget;
    let mut app = App::with_session(Owner::Log);
    app.stick = true;
    let mut rt = start(app);
    focus(&mut rt, LOG);
    assert_eq!(offset(&rt, LOG), 500.);
    assert!(key(&mut rt, EditKey::PageDown));
    assert!(rt.scroll_to(LOG, ScrollTarget::Offset { x: 0., y: 75. }));
    rt.apply(Message::Rows(40)).unwrap();
    render(&mut rt);
    assert_eq!(offset(&rt, LOG), 175.);
    assert_eq!(press(&mut rt, EditKey::End), 700.);
}

#[test]
fn moving_to_a_session_between_input_and_layout_discards_the_plain_page() {
    for owner in [Owner::Log, Owner::Panel] {
        let mut rt = start(App::new(owner));
        let id = rt.app().owner_id();
        focus(&mut rt, id);
        assert!(key(&mut rt, EditKey::PageDown));
        rt.apply(Message::NewSession).unwrap();
        assert!(!key(&mut rt, EditKey::PageDown));
        render(&mut rt);
        assert_eq!(offset(&rt, LOG), 0.);
        assert_eq!(press(&mut rt, EditKey::PageDown), 100.);
    }
}

#[test]
fn a_session_without_an_enabled_scroll_binding_cannot_move_the_log() {
    let mut rt = start(App::with_session(Owner::None));
    focus(&mut rt, LOG);
    assert!(!key(&mut rt, EditKey::PageDown));
    rt.apply(Message::Page(ScrollPage::Latest)).unwrap();
    render(&mut rt);
    assert_eq!(offset(&rt, LOG), 0.);
    rt.apply(Message::SetOwner(Owner::Log)).unwrap();
    render(&mut rt);
    assert_eq!(press(&mut rt, EditKey::PageDown), 100.);
}

#[test]
fn a_dialog_blocks_queued_background_pages_until_it_closes() {
    let mut rt = start(App::with_session(Owner::Panel));
    let session = rt.app().session.clone().unwrap();
    rt.apply(Message::Modal(true)).unwrap();
    render(&mut rt);
    rt.queue()
        .scroll_page(PANEL, LOG, &session, ScrollPage::Latest);
    render(&mut rt);
    assert_eq!(offset(&rt, LOG), 0.);
    rt.queue()
        .scroll_page(PANEL, LOG, &session, ScrollPage::PageDown);
    rt.apply(Message::Modal(false)).unwrap();
    render(&mut rt);
    assert_eq!(offset(&rt, LOG), 0.);
    rt.queue()
        .scroll_page(PANEL, LOG, &session, ScrollPage::PageDown);
    render(&mut rt);
    assert_eq!(offset(&rt, LOG), 100.);
}
