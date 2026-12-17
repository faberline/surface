use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;

use surface::{Direction, Length, Node, Role, Style};
use surface_app::devtools_wait::{NodeWaitState, WaitCondition};
use surface_app::{Application, Key, KeyOutcome, KeyPress, Modifiers, View};
use surface_driver::{Driver, DriverError, Selector, SelectorState};

#[derive(Clone, Debug)]
enum Msg {
    Text(String),
    ToggleCheck,
    Select(usize),
}

struct CoverageApp {
    text: String,
    checked: bool,
    selected: usize,
    ready: bool,
    bg_flag: Arc<AtomicBool>,
}

impl CoverageApp {
    fn new() -> Self {
        Self {
            text: "hello".to_owned(),
            checked: false,
            selected: 0,
            ready: false,
            bg_flag: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl Application for CoverageApp {
    type Message = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Text(v) => self.text = v,
            Msg::ToggleCheck => self.checked = !self.checked,
            Msg::Select(idx) => self.selected = idx,
        }
    }

    fn wake(&mut self) {
        if self.bg_flag.load(Ordering::Acquire) {
            self.ready = true;
        }
    }

    fn view(&self) -> View<Msg> {
        let mut children = vec![
            View::new(
                Node::new(Role::TextInput, "Editor")
                    .id("editor")
                    .text(&self.text)
                    .styled(Style {
                        width: Length::Px(220.),
                        height: Length::Px(32.),
                        ..Default::default()
                    }),
            )
            .on_input(Msg::Text),
            View::new(
                Node::new(Role::Checkbox, "Agree")
                    .id("agree")
                    .checked(self.checked)
                    .styled(Style {
                        width: Length::Px(120.),
                        height: Length::Px(28.),
                        ..Default::default()
                    }),
            )
            .on_press(Msg::ToggleCheck),
            View::new(
                Node::new(Role::Button, "Disabled Action")
                    .id("disabled-btn")
                    .disabled(true)
                    .styled(Style {
                        width: Length::Px(120.),
                        height: Length::Px(28.),
                        ..Default::default()
                    }),
            ),
            View::new(
                Node::new(Role::Tab, "Tab One")
                    .id("tab-0")
                    .selected(self.selected == 0)
                    .styled(Style {
                        width: Length::Px(100.),
                        height: Length::Px(28.),
                        ..Default::default()
                    }),
            )
            .on_press(Msg::Select(0)),
            View::new(
                Node::new(Role::Tab, "Tab Two")
                    .id("tab-1")
                    .selected(self.selected == 1)
                    .styled(Style {
                        width: Length::Px(100.),
                        height: Length::Px(28.),
                        ..Default::default()
                    }),
            )
            .on_press(Msg::Select(1)),
            View::new(
                Node::new(Role::Group, "Scroller")
                    .id("scroller")
                    .styled(Style {
                        width: Length::Px(200.),
                        height: Length::Px(80.),
                        direction: Direction::Column,
                        clip: true,
                        ..Default::default()
                    }),
            )
            .children((0..6).map(|i| {
                View::new(
                    Node::new(Role::Label, format!("Row {i}"))
                        .id(format!("row-{i}"))
                        .text(format!("Row {i}"))
                        .styled(Style {
                            width: Length::Px(180.),
                            height: Length::Px(40.),
                            ..Default::default()
                        }),
                )
            })),
        ];

        if self.ready {
            children.push(View::new(
                Node::new(Role::Label, "Ready Banner")
                    .id("ready")
                    .text("async-complete")
                    .styled(Style {
                        width: Length::Px(140.),
                        height: Length::Px(24.),
                        ..Default::default()
                    }),
            ));
        }

        View::new(Node::new(Role::Main, "Root").id("root").styled(Style {
            width: Length::Px(400.),
            height: Length::Px(400.),
            direction: Direction::Column,
            ..Default::default()
        }))
        .children(children)
    }
}

#[test]
fn selectors_cover_all_builders_states_and_error_cases() {
    let mut driver = Driver::new(CoverageApp::new(), (400., 400.)).expect("driver init");

    // Builder chaining: by_role, by_name, .id(), .role(), .name(), .with_state()
    let agree = driver
        .query(
            &Selector::by_role(Role::Checkbox)
                .name("Agree")
                .id("agree")
                .with_state(SelectorState::Enabled),
        )
        .expect("agree checkbox");
    assert_eq!(agree.id, "agree");

    let disabled = driver
        .query(&Selector::by_name("Disabled Action").with_state(SelectorState::Disabled))
        .expect("disabled button");
    assert_eq!(disabled.id, "disabled-btn");

    // Selected state selector
    let tab0 = driver
        .query(&Selector::by_role(Role::Tab).with_state(SelectorState::Selected))
        .expect("selected tab");
    assert_eq!(tab0.id, "tab-0");

    // Checked state starts absent, becomes matched after click
    assert!(matches!(
        driver.query(&Selector::by_id("agree").with_state(SelectorState::Checked)),
        Err(DriverError::SelectorNotFound(_))
    ));
    driver
        .click(&Selector::by_id("agree"))
        .expect("click agree");
    let checked = driver
        .query(
            &Selector::by_id("agree")
                .role(Role::Checkbox)
                .with_state(SelectorState::Checked),
        )
        .expect("checked agree");
    assert_eq!(checked.id, "agree");

    // Focused state matches after clicking editor
    driver
        .click(&Selector::by_id("editor"))
        .expect("click editor");
    let focused = driver
        .query(&Selector::by_role(Role::TextInput).with_state(SelectorState::Focused))
        .expect("focused editor");
    assert_eq!(focused.id, "editor");

    // Ambiguous selector returns AmbiguousSelector with matched ids
    let err = driver
        .query(&Selector::by_role(Role::Tab))
        .expect_err("two tabs must be ambiguous");
    match err {
        DriverError::AmbiguousSelector { count, ids } => {
            assert_eq!(count, 2);
            assert!(ids.contains(&"tab-0".to_owned()));
            assert!(ids.contains(&"tab-1".to_owned()));
        }
        other => panic!("expected AmbiguousSelector, got {other:?}"),
    }

    // Accessors
    assert!(driver.app().checked);
    assert_eq!(driver.now_ms(), 0.0);
    driver.advance_ms(32.0).expect("advance");
    assert_eq!(driver.now_ms(), 32.0);
    assert!(driver.runtime().focused() == Some("editor"));
    let _ = driver.runtime_mut();
    assert!(!driver.trace_jsonl().is_empty());
}

#[test]
fn press_key_copy_cut_paste_and_scroll_and_drag() {
    let mut driver = Driver::new(CoverageApp::new(), (400., 400.)).expect("driver init");

    // Click editor, select all (Cmd/Ctrl+A), Copy, Paste, then Cut and Paste.
    driver
        .click(&Selector::by_id("editor"))
        .expect("focus editor");
    let primary = Modifiers {
        control: true,
        ..Default::default()
    };
    let _ = driver
        .press_key(KeyPress::new(Key::Character("a".to_owned()), primary))
        .expect("select all");

    let copy_outcome = driver
        .press_key(KeyPress::new(Key::Character("c".to_owned()), primary))
        .expect("copy");
    assert!(matches!(copy_outcome, KeyOutcome::Copy));

    let cut_outcome = driver
        .press_key(KeyPress::new(Key::Character("x".to_owned()), primary))
        .expect("cut");
    assert!(matches!(cut_outcome, KeyOutcome::Cut));
    assert_eq!(driver.app().text, "");

    let paste_outcome = driver
        .press_key(KeyPress::new(Key::Character("v".to_owned()), primary))
        .expect("paste");
    assert!(matches!(paste_outcome, KeyOutcome::Paste));
    assert_eq!(driver.app().text, "hello");

    // Unused / navigation key route
    let unused = driver
        .press_key(KeyPress::new(Key::F12, Modifiers::default()))
        .expect("f12");
    assert!(matches!(unused, KeyOutcome::Unused | KeyOutcome::Consumed));

    // Scroll over scroll area
    let scroller = driver
        .query(&Selector::by_id("scroller"))
        .expect("scroller");
    let cx = scroller.bounds.x + scroller.bounds.width * 0.5;
    let cy = scroller.bounds.y + scroller.bounds.height * 0.5;
    driver.scroll((cx, cy), (0.0, 48.0)).expect("scroll");

    // Drag with steps=0 clamped to 1
    driver
        .drag((cx, cy), (cx + 10.0, cy + 10.0), 0)
        .expect("drag");
}

#[test]
fn wait_helpers_timeout_and_realtime_background_queue() {
    let mut driver = Driver::new(CoverageApp::new(), (400., 400.)).expect("driver init");

    // Idle wait succeeds immediately
    driver.wait_idle(64.0).expect("idle");

    // wait_for timeout when condition never holds
    let timeout = driver
        .wait_for("ready", NodeWaitState::Present, 40.0)
        .expect_err("ready node absent should time out");
    assert!(matches!(timeout, DriverError::Timeout(_)));
    assert!(driver.now_ms() >= 40.0);

    // wait_text matches existing editor text, and times out for absent text
    driver
        .wait_text(Some("row-0"), Some("Row 0"), None, 32.0)
        .expect("row-0 text");
    let text_timeout = driver
        .wait_text(Some("row-0"), None, Some("nonexistent"), 16.0)
        .expect_err("missing text should time out");
    assert!(matches!(text_timeout, DriverError::Timeout(_)));

    // wait_realtime timeout path
    let rt_timeout = driver
        .wait_realtime(
            &WaitCondition::Node {
                id: "ready".to_owned(),
                state: NodeWaitState::Present,
            },
            Duration::from_millis(15),
        )
        .expect_err("realtime should time out");
    assert!(matches!(rt_timeout, DriverError::Timeout(_)));

    // wait_realtime success path when a background thread signals wake()
    let flag = Arc::clone(&driver.app().bg_flag);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(10));
        flag.store(true, Ordering::Release);
    });
    let queue = driver.runtime().queue();
    let _ = queue;
    driver
        .wait_realtime(
            &WaitCondition::Text {
                id: Some("ready".to_owned()),
                equals: Some("async-complete".to_owned()),
                contains: None,
            },
            Duration::from_millis(500),
        )
        .expect("background signal should satisfy wait_realtime");
    assert!(driver.app().ready);
}

#[test]
fn write_evidence_creates_bundle_and_refuses_overwrite() {
    let driver = Driver::new(CoverageApp::new(), (400., 400.)).expect("driver init");
    let dir = std::env::temp_dir().join(format!(
        "surface-driver-cov-evidence-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);

    let paths = driver
        .write_evidence(&dir, "case1", "expected failure detail")
        .expect("write evidence");
    assert!(paths.snapshot.exists());
    assert!(paths.trace.exists());
    assert_eq!(
        std::fs::read_to_string(&paths.reason).unwrap(),
        "expected failure detail"
    );

    // Second write with the same label must fail with AlreadyExists (never overwrite).
    let dup = driver
        .write_evidence(&dir, "case1", "second")
        .expect_err("overwrite must be refused");
    assert!(matches!(dup, DriverError::Io(_)));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn empty_clipboard_and_empty_selections_do_not_destroy_editor_contents_or_clipboard() {
    let mut driver = Driver::new(CoverageApp::new(), (400., 400.)).unwrap();
    driver.click(&Selector::by_id("editor")).unwrap();
    let command = |key: &str| {
        KeyPress::new(
            Key::Character(key.to_owned()),
            Modifiers {
                control: true,
                ..Default::default()
            },
        )
    };
    driver.press_key(command("a")).unwrap();
    assert!(matches!(
        driver.press_key(command("v")).unwrap(),
        KeyOutcome::Paste
    ));
    assert_eq!(driver.app().text, "hello");
    assert!(matches!(
        driver.press_key(command("x")).unwrap(),
        KeyOutcome::Cut
    ));
    assert_eq!(driver.app().text, "");
    driver.press_key(command("c")).unwrap();
    driver.press_key(command("x")).unwrap();
    driver.press_key(command("v")).unwrap();
    assert_eq!(driver.app().text, "hello");
}

#[test]
fn anonymous_nodes_are_queryable_and_never_match_absent_focus() {
    struct Preview;
    impl Application for Preview {
        type Message = ();
        fn update(&mut self, (): ()) {}
        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Window, "Preview"))
                .children([View::new(Node::new(Role::Text, "Title").text("Overview"))])
        }
    }
    let mut driver = Driver::new(Preview, (180., 80.)).unwrap();
    let text = Selector::by_name("Title");
    let title = driver.query(&text).unwrap();
    assert!(title.bounds.width > 0.);
    assert_eq!(
        title.id,
        format!(
            "{:?}",
            driver.runtime().dom().by_role_name(Role::Text, "Title")[0]
        )
    );
    assert!(driver
        .query_all(&text.with_state(SelectorState::Focused))
        .is_empty());
    driver.runtime_mut().wake().unwrap();
    assert!(driver.query_all(&Selector::by_name("Title")).is_empty());
}
