//! Record and replay tests (issue #160, O15).
#![cfg(feature = "devtools")]

use surface::testing::FixedMetrics;
use surface::{Color, Direction, Easing, Length, Node, Role, Style, Transition};
use surface_app::replay::{run, run_with_options, ReplayError, ReplayOptions, ReplayRecorder};
use surface_app::{Application, Event, Key, KeyPress, Modifiers, Runtime, View};

#[derive(Clone, Debug)]
enum Msg {
    Name(String),
    Toggle,
    ExternalWake,
}

struct DemoApp {
    name: String,
    toggled: bool,
    woken: bool,
    diverge_toggle: bool,
}

impl DemoApp {
    fn normal() -> Self {
        Self {
            name: String::new(),
            toggled: false,
            woken: false,
            diverge_toggle: false,
        }
    }

    fn divergent() -> Self {
        Self {
            diverge_toggle: true,
            ..Self::normal()
        }
    }
}

impl Application for DemoApp {
    type Message = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Name(v) => self.name = v,
            Msg::Toggle => {
                if !self.diverge_toggle {
                    self.toggled = !self.toggled;
                }
            }
            Msg::ExternalWake => self.woken = true,
        }
    }

    fn view(&self) -> View<Msg> {
        let mut children = vec![
            View::new(
                Node::new(Role::TextInput, "Name")
                    .id("name")
                    .text(&self.name)
                    .styled(Style {
                        width: Length::Px(200.),
                        height: Length::Px(32.),
                        ..Default::default()
                    }),
            )
            .on_input(Msg::Name),
            View::new(
                Node::new(Role::Button, "Toggle")
                    .id("toggle")
                    .text(if self.toggled { "On" } else { "Off" })
                    .styled(Style {
                        width: Length::Px(120.),
                        height: Length::Px(32.),
                        background: if self.toggled {
                            Color::rgb(200, 50, 50)
                        } else {
                            Color::rgb(50, 100, 200)
                        },
                        transition: Some(Transition {
                            duration_ms: 200.,
                            easing: Easing::Linear,
                        }),
                        ..Default::default()
                    }),
            )
            .on_press(Msg::Toggle),
        ];
        if self.woken {
            children.push(View::new(
                Node::new(Role::Text, "Woken").id("woken").text("Woken"),
            ));
        }
        View::new(Node::new(Role::Group, "Root").id("root").styled(Style {
            direction: Direction::Column,
            width: Length::Px(320.),
            height: Length::Px(240.),
            ..Default::default()
        }))
        .children(children)
    }
}

fn record_session(reduced_motion: bool, with_wake: bool) -> (String, String) {
    let mut runtime = Runtime::new(DemoApp::normal()).unwrap();
    runtime.attach_replay(ReplayRecorder::new("DemoApp", (320., 240.), 1.0));
    let mut metrics = FixedMetrics;

    runtime.set_time(0.);
    if reduced_motion {
        runtime.set_reduced_motion(true);
    }
    runtime.render_extended(320., 240., &mut metrics).unwrap();

    // Focus and type into text field.
    runtime.set_time(16.);
    runtime
        .dispatch(Event::PointerDown { x: 40., y: 16. })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp { x: 40., y: 16. })
        .unwrap();
    runtime.dispatch(Event::Text("Ada".into())).unwrap();
    runtime
        .key(&KeyPress::new(Key::Tab, Modifiers::default()))
        .unwrap();

    // Click button to trigger transition.
    runtime.set_time(32.);
    runtime.activate("toggle").unwrap();
    runtime.render_extended(320., 240., &mut metrics).unwrap();

    // Advance mid-transition (100 ms into 200 ms transition).
    runtime.set_time(132.);
    runtime.render_extended(320., 240., &mut metrics).unwrap();

    if with_wake {
        runtime.queue().post(Msg::ExternalWake);
        runtime.wake().unwrap();
        runtime.render_extended(320., 240., &mut metrics).unwrap();
    }

    let expected_dom = runtime.export_dom().unwrap();
    let recorder = runtime.detach_replay().unwrap();
    let replay_jsonl = recorder.finish(&runtime).unwrap();
    (replay_jsonl, expected_dom)
}

// Row 1: Record and replay give the same DOM export.
#[test]
fn record_and_replay_produce_identical_dom_export() {
    let (jsonl, expected_dom) = record_session(false, false);
    assert!(jsonl.starts_with("{\"schema\":\"surface.replay.v1\""));

    let mut metrics = FixedMetrics;
    let export = run(DemoApp::normal(), &jsonl, &mut metrics).unwrap();
    assert_eq!(serde_json::to_string_pretty(&export).unwrap(), expected_dom);
}

// Row 2: Replay is deterministic across 20 runs.
#[test]
fn replay_is_deterministic_across_twenty_runs() {
    let (jsonl, expected_dom) = record_session(false, false);
    for i in 0..20 {
        let mut metrics = FixedMetrics;
        let export = run(DemoApp::normal(), &jsonl, &mut metrics).unwrap();
        assert_eq!(
            serde_json::to_string_pretty(&export).unwrap(),
            expected_dom,
            "run {i} differed"
        );
    }
}

// Row 3: An edited, removed, or swapped step fails with ReplayError::Edited.
#[test]
fn edited_or_reordered_step_fails_integrity_check() {
    let (jsonl, _) = record_session(false, false);
    let mut metrics = FixedMetrics;

    // 1. Edit one coordinate.
    let edited = jsonl.replacen("40.0", "41.0", 1);
    assert_ne!(edited, jsonl);
    assert!(matches!(
        run(DemoApp::normal(), &edited, &mut metrics),
        Err(ReplayError::Edited { .. })
    ));

    // 2. Swap two step lines.
    let mut lines: Vec<&str> = jsonl.lines().collect();
    assert!(lines.len() >= 5);
    lines.swap(2, 3);
    let swapped = lines.join("\n") + "\n";
    assert!(matches!(
        run(DemoApp::normal(), &swapped, &mut metrics),
        Err(ReplayError::Edited { .. })
    ));
}

// Row 4: A divergent app fails with ReplayError::Diverged including first differing path.
#[test]
fn divergent_app_fails_with_first_differing_path() {
    let (jsonl, _) = record_session(false, false);
    let mut metrics = FixedMetrics;
    let err = run(DemoApp::divergent(), &jsonl, &mut metrics).unwrap_err();
    match err {
        ReplayError::Diverged {
            first_diff_path,
            expected_hash,
            actual_hash,
            ..
        } => {
            assert_ne!(expected_hash, actual_hash);
            assert!(
                !first_diff_path.is_empty(),
                "expected non-empty first_diff_path"
            );
        }
        other => panic!("expected ReplayError::Diverged, got {other:?}"),
    }
}

// Row 5: An incomplete recording (saw wake) is refused unless allow_incomplete is set.
#[test]
fn incomplete_recording_is_refused_unless_allowed() {
    let (jsonl, _) = record_session(false, true);
    let mut metrics = FixedMetrics;
    assert!(matches!(
        run(DemoApp::normal(), &jsonl, &mut metrics),
        Err(ReplayError::Incomplete)
    ));

    // With allow_incomplete, replay proceeds past the incomplete check (and diverges
    // because the external wake was not replayed).
    let res = run_with_options(
        DemoApp::normal(),
        &jsonl,
        &mut metrics,
        ReplayOptions {
            allow_incomplete: true,
        },
    );
    assert!(matches!(res, Err(ReplayError::Diverged { .. })));
}

// Row 6: Reduced motion and time are replayed identically.
#[test]
fn reduced_motion_and_time_replay_identically() {
    let (jsonl, expected_dom) = record_session(true, false);
    assert!(jsonl.contains("\"type\":\"reduced_motion\""));
    let mut metrics = FixedMetrics;
    let export = run(DemoApp::normal(), &jsonl, &mut metrics).unwrap();
    assert_eq!(serde_json::to_string_pretty(&export).unwrap(), expected_dom);
}

// Open decision 3: Redacted recordings replace Text/InputValue and refuse exact replay,
// and save_to_file uses create_new + mode 0600 on unix.
#[test]
fn redacted_recording_redacts_text_and_save_uses_create_new_0600() {
    let mut runtime = Runtime::new(DemoApp::normal()).unwrap();
    runtime.attach_replay(ReplayRecorder::new("DemoApp", (320., 240.), 1.0).with_redact(true));
    let mut metrics = FixedMetrics;
    runtime.render_extended(320., 240., &mut metrics).unwrap();
    runtime
        .dispatch(Event::PointerDown { x: 40., y: 16. })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp { x: 40., y: 16. })
        .unwrap();
    runtime
        .dispatch(Event::Text("super-secret-password".into()))
        .unwrap();
    let recorder = runtime.detach_replay().unwrap();
    let jsonl = recorder.finish(&runtime).unwrap();

    assert!(!jsonl.contains("super-secret-password"));
    assert!(jsonl.contains("\"redacted\":true"));
    assert!(matches!(
        run(DemoApp::normal(), &jsonl, &mut metrics),
        Err(ReplayError::Redacted)
    ));

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("surface-replay-{nanos}.jsonl"));
    recorder.save_to_file(&runtime, &path).unwrap();
    // Second write must fail (create_new).
    assert!(recorder.save_to_file(&runtime, &path).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "replay file must have mode 0600");
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn malformed_recordings_report_the_header_or_trailer_before_dispatch() {
    let (stream, _) = record_session(false, false);
    let mut lines: Vec<_> = stream.lines().collect();
    let end_line = lines.len();
    for (line, expected) in [("", 1), ("not-json\n{}", 1)] {
        assert!(
            matches!(run(DemoApp::normal(),line,&mut FixedMetrics),Err(ReplayError::Parse{line,..}) if line==expected)
        );
    }
    let mut header: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    header["schema"] = "surface.unknown".into();
    let wrong = stream.replacen(lines[0], &header.to_string(), 1);
    assert!(
        matches!(run(DemoApp::normal(),&wrong,&mut FixedMetrics),Err(ReplayError::Schema(s)) if s=="surface.unknown")
    );

    let mut end: serde_json::Value = serde_json::from_str(lines.pop().unwrap()).unwrap();
    end["type"] = "frame".into();
    let body = lines.join("\n");
    for tail in ["{".to_owned(), end.to_string()] {
        let recording = format!("{body}\n{tail}\n");
        assert!(
            matches!(run(DemoApp::normal(),&recording,&mut FixedMetrics),Err(ReplayError::Parse{line,..}) if line==end_line)
        );
    }
}

#[test]
fn replay_distinguishes_extra_missing_and_truncated_dom_entries() {
    let (stream, dom) = record_session(false, false);
    let (body, trailer) = stream.trim_end().rsplit_once('\n').unwrap();
    let mut end: serde_json::Value = serde_json::from_str(trailer).unwrap();
    let original: serde_json::Value = serde_json::from_str(&dom).unwrap();
    let mut changed = original.clone();
    changed["extra"] = true.into();
    let mut missing = original.clone();
    missing.as_object_mut().unwrap().remove("version").unwrap();
    let mut short = original.clone();
    let nodes = short["dom"]["nodes"].as_array_mut().unwrap();
    nodes.pop().unwrap();
    let index = nodes.len();
    for (expected, path) in [
        (changed.to_string(), "$.extra".to_owned()),
        (missing.to_string(), "$.version".to_owned()),
        (short.to_string(), format!("$.dom.nodes[{index}]")),
        ("{".to_owned(), "$".to_owned()),
        (format!(" {dom}"), "$".to_owned()),
    ] {
        end["dom"] = expected.into();
        let stream = format!("{body}\n{end}\n");
        match run(DemoApp::normal(), &stream, &mut FixedMetrics) {
            Err(ReplayError::Diverged {
                first_diff_path,
                expected_hash,
                actual_hash,
                ..
            }) => {
                assert_eq!(first_diff_path, path);
                assert_ne!(expected_hash, actual_hash);
            }
            _ => panic!("expected divergence at {path}"),
        }
    }
}

#[test]
fn text_typed_into_a_password_field_is_not_recorded() {
    struct Secret(String);
    impl Application for Secret {
        type Message = String;
        fn update(&mut self, value: String) {
            self.0 = value;
        }
        fn view(&self) -> View<String> {
            View::new(
                Node::new(Role::TextInput, "Password")
                    .id("password")
                    .text(&self.0)
                    .text_input_hints(
                        surface::TextInputHints::new().password(surface::PasswordMode::Hidden),
                    )
                    .styled(Style {
                        width: Length::Px(200.),
                        height: Length::Px(32.),
                        ..Default::default()
                    }),
            )
            .on_input(|value| value)
        }
    }
    let mut runtime = Runtime::new(Secret(String::new())).unwrap();
    runtime.attach_replay(ReplayRecorder::new("Secret", (320., 240.), 1.0));
    runtime.render(320., 240., &mut FixedMetrics).unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    runtime.dispatch(Event::Text("hunter2".into())).unwrap();
    runtime
        .dispatch(Event::Ime(surface_app::ImeEvent::Commit("密碼".into())))
        .unwrap();
    runtime
        .key(&KeyPress::new(
            Key::Character("q".into()),
            Modifiers::default(),
        ))
        .unwrap();
    runtime.render(320., 240., &mut FixedMetrics).unwrap();
    assert_eq!(runtime.app().0, "hunter2密碼");
    let recorder = runtime.detach_replay().unwrap();
    assert!(!recorder.is_complete(), "a composition is left out");
    let jsonl = format!("{recorder:?}");
    assert!(!jsonl.contains("hunter2"), "{jsonl}");
    assert!(!jsonl.contains("密碼"), "{jsonl}");
    assert!(!jsonl.contains("\"q\""), "{jsonl}");
}

// Issue #448: Space activates on release, and the recording keeps it.
#[test]
fn a_space_activation_on_release_replays() {
    let mut runtime = Runtime::new(DemoApp::normal()).unwrap();
    runtime.attach_replay(ReplayRecorder::new("DemoApp", (320., 240.), 1.0));
    let mut metrics = FixedMetrics;
    runtime.set_time(0.);
    runtime.render_extended(320., 240., &mut metrics).unwrap();
    for _ in 0..2 {
        runtime
            .dispatch(surface_app::Event::FocusNext { reverse: false })
            .unwrap();
    }
    assert_eq!(runtime.focused(), Some("toggle"));
    assert!(!runtime
        .key(&KeyPress::new(Key::Space, Modifiers::default()))
        .unwrap());
    runtime.dispatch(Event::Activate).unwrap();
    assert!(!runtime.app().toggled);
    runtime.key_released(&Key::Space);
    assert!(runtime.app().toggled);
    runtime.set_time(500.);
    runtime.render_extended(320., 240., &mut metrics).unwrap();
    let expected = runtime.export_dom().unwrap();
    let jsonl = runtime.detach_replay().unwrap().finish(&runtime).unwrap();

    let export = run(DemoApp::normal(), &jsonl, &mut metrics).unwrap();
    assert_eq!(serde_json::to_string_pretty(&export).unwrap(), expected);
}
