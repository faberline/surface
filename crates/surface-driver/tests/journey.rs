//! Headless driver journey and unit tests (issue #159, O14, carrying #68).
use std::time::{Duration, Instant};
use surface::{Color, Direction, Easing, Length, Node, RangeValue, Role, Style, Transition};
use surface_app::devtools_wait::{NodeWaitState, WaitCondition};
use surface_app::{Application, Key, KeyPress, Modifiers, View};
use surface_driver::{Driver, DriverError, Selector, SelectorState};

#[derive(Clone, Debug)]
enum Msg {
    Name(String),
    Toggle,
    Slider(f64),
    WorkerDone,
}

struct GalleryFixture {
    name: String,
    toggled: bool,
    slider: f64,
    worker_done: bool,
    transition_ms: f64,
}

impl Application for GalleryFixture {
    type Message = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Name(v) => self.name = v,
            Msg::Toggle => self.toggled = !self.toggled,
            Msg::Slider(v) => self.slider = v,
            Msg::WorkerDone => self.worker_done = true,
        }
    }

    fn view(&self) -> View<Msg> {
        let box_style = Style {
            width: Length::Px(120.),
            height: Length::Px(32.),
            background: if self.toggled {
                Color::rgb(200, 40, 40)
            } else {
                Color::rgb(40, 80, 200)
            },
            transition: Some(Transition {
                duration_ms: self.transition_ms as f32,
                easing: Easing::Linear,
            }),
            ..Default::default()
        };

        let mut children = vec![
            View::new(
                Node::new(Role::TextInput, "Full Name")
                    .id("name")
                    .text(&self.name)
                    .styled(Style {
                        width: Length::Px(220.),
                        height: Length::Px(32.),
                        ..Default::default()
                    }),
            )
            .on_input(Msg::Name),
            View::new(
                Node::new(Role::Button, "Submit")
                    .id("submit")
                    .text("Submit")
                    .styled(Style {
                        width: Length::Px(100.),
                        height: Length::Px(32.),
                        ..Default::default()
                    }),
            )
            .on_press(Msg::Toggle),
            View::new(
                Node::new(Role::Button, "Duplicate")
                    .id("dup-1")
                    .text("Duplicate")
                    .styled(Style {
                        width: Length::Px(100.),
                        height: Length::Px(32.),
                        ..Default::default()
                    }),
            )
            .on_press(Msg::Toggle),
            View::new(
                Node::new(Role::Button, "Duplicate")
                    .id("dup-2")
                    .text("Duplicate")
                    .styled(Style {
                        width: Length::Px(100.),
                        height: Length::Px(32.),
                        ..Default::default()
                    }),
            )
            .on_press(Msg::Toggle),
            View::new(
                Node::new(Role::Slider, "Volume")
                    .id("volume")
                    .range(RangeValue {
                        min: 0.,
                        max: 100.,
                        step: 1.,
                        value: self.slider,
                    })
                    .styled(Style {
                        width: Length::Px(200.),
                        height: Length::Px(24.),
                        ..Default::default()
                    }),
            )
            .on_value(Msg::Slider),
            View::new(
                Node::new(Role::Group, "Animated")
                    .id("anim")
                    .styled(box_style),
            ),
        ];
        if self.worker_done {
            children.push(View::new(
                Node::new(Role::Text, "Worker Finished")
                    .id("worker-badge")
                    .text("Worker Finished"),
            ));
        }
        View::new(Node::new(Role::Group, "Root").id("root").styled(Style {
            direction: Direction::Column,
            width: Length::Px(480.),
            height: Length::Px(400.),
            ..Default::default()
        }))
        .children(children)
    }
}

fn fixture(transition_ms: f64) -> GalleryFixture {
    GalleryFixture {
        name: String::new(),
        toggled: false,
        slider: 0.,
        worker_done: false,
        transition_ms,
    }
}

// Row 1: Full headless journey (query, type, key_stroke, click, drag, wait_idle, snapshot, trace).
#[test]
fn headless_journey_exercises_selectors_actions_waits_and_trace() {
    let mut driver = Driver::new(fixture(100.), (480., 400.)).unwrap();

    // Query text field by role and name, type into it, and press Backspace via key_stroke.
    let field = Selector::by_role(Role::TextInput).name("Full Name");
    driver.type_text(&field, "Ada!").unwrap();
    driver
        .press_key(KeyPress {
            key: Key::Backspace,
            modifiers: Modifiers::default(),
            repeat: false,
        })
        .unwrap();
    assert_eq!(driver.app().name, "Ada");

    // Click button by id.
    driver.click(&Selector::by_id("submit")).unwrap();
    assert!(driver.app().toggled);

    // Drag slider from left to right.
    let slider = driver.query(&Selector::by_id("volume")).unwrap();
    let y = slider.bounds.y + slider.bounds.height * 0.5;
    driver
        .drag((slider.bounds.x + 10., y), (slider.bounds.x + 170., y), 6)
        .unwrap();
    assert!(
        driver.app().slider > 50.,
        "expected slider > 50 after drag, got {}",
        driver.app().slider
    );

    // Wait for idle (completes the 100 ms transition in virtual time).
    driver.wait_idle(500.).unwrap();

    // Snapshot and trace contain the recorded Input events.
    let snap = driver.snapshot();
    assert!(!snap.dom.nodes.is_empty());
    let trace = driver.trace_jsonl();
    assert!(
        trace.contains("\"kind\":\"Input\""),
        "expected Input records in trace"
    );
}

// Row 2: Selectors report ambiguity and not-found clearly.
#[test]
fn selectors_report_ambiguity_and_not_found() {
    let driver = Driver::new(fixture(100.), (480., 400.)).unwrap();

    let err = driver
        .query(&Selector::by_role(Role::Button).name("Duplicate"))
        .unwrap_err();
    let msg = err.to_string();
    assert!(
        matches!(err, DriverError::AmbiguousSelector { count: 2, .. }),
        "expected AmbiguousSelector(2), got {err:?}"
    );
    assert!(msg.contains("dup-1") && msg.contains("dup-2"), "{msg}");

    let missing = driver
        .query(&Selector::by_id("does-not-exist").with_state(SelectorState::Enabled))
        .unwrap_err();
    assert!(matches!(missing, DriverError::SelectorNotFound(_)));
}

// Row 3: Virtual-time wait advances a 2 s transition in milliseconds of real time.
#[test]
fn virtual_time_wait_completes_two_second_transition_instantly() {
    let mut driver = Driver::new(fixture(2000.), (480., 400.)).unwrap();
    driver.click(&Selector::by_id("submit")).unwrap();
    assert!(driver.runtime().needs_frame());

    let start = Instant::now();
    driver.wait_idle(3000.).unwrap();
    let elapsed = start.elapsed();

    assert!(!driver.runtime().needs_frame());
    assert!(driver.now_ms() >= 2000.);
    assert!(
        elapsed < Duration::from_millis(500),
        "virtual-time wait took too long in real time: {elapsed:?}"
    );
}

// Row 4: Wait timeout includes exact reason text.
#[test]
fn wait_timeout_includes_reason_text() {
    let mut driver = Driver::new(fixture(2000.), (480., 400.)).unwrap();
    let err = driver
        .wait_for("never-appears", NodeWaitState::Present, 100.)
        .unwrap_err();
    let msg = err.to_string();
    assert!(matches!(err, DriverError::Timeout(_)));
    assert!(
        msg.contains("never-appears") && msg.contains("absent"),
        "unexpected timeout reason: {msg}"
    );
}

// Row 5: Evidence bundle writes files and refuses to overwrite existing ones.
#[test]
fn evidence_bundle_never_overwrites_existing_files() {
    let driver = Driver::new(fixture(100.), (480., 400.)).unwrap();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("surface-driver-ev-{nanos}"));
    let paths = driver
        .write_evidence(&dir, "case1", "timed out waiting for node")
        .unwrap();
    assert!(paths.snapshot.exists());
    assert!(paths.trace.exists());
    assert!(paths.reason.exists());

    // Second write to the same label must fail without overwriting.
    let second = driver.write_evidence(&dir, "case1", "second reason");
    assert!(second.is_err(), "second write should refuse to overwrite");
    assert_eq!(
        std::fs::read_to_string(&paths.reason).unwrap(),
        "timed out waiting for node"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// Real-time deadline wait (2026-12-13 scope update) calling Runtime::wake.
#[test]
fn realtime_wait_polls_wake_until_condition_is_true() {
    let mut driver = Driver::new(fixture(100.), (480., 400.)).unwrap();
    let queue = driver.runtime().queue();
    queue.post(Msg::WorkerDone);
    driver
        .wait_realtime(
            &WaitCondition::Node {
                id: "worker-badge".into(),
                state: NodeWaitState::Present,
            },
            Duration::from_millis(500),
        )
        .unwrap();
    assert!(driver.app().worker_done);
}

// Row 6: Optional GPU screenshot step (ignored by default, run by scripts/check-gpu.sh).
#[cfg(feature = "gpu")]
#[ignore = "needs a real GPU adapter; run with sh scripts/check-gpu.sh"]
#[test]
fn gpu_journey_screenshot() {
    let mut driver = Driver::new(fixture(100.), (480., 400.)).unwrap();
    driver.click(&Selector::by_id("submit")).unwrap();
    driver.wait_idle(500.).unwrap();
    let out = std::env::var_os("SURFACE_GPU_EVIDENCE")
        .map(|path| std::path::PathBuf::from(path).with_file_name("gpu-journey.png"))
        .unwrap_or_else(|| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../artifacts/gpu-journey.png")
        });
    let _ = std::fs::remove_file(&out);
    driver.capture_png(&out).unwrap();
    let bytes = std::fs::read(&out).unwrap();
    assert!(bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));
}
