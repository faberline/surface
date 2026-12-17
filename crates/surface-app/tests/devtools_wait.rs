//! Headless tests for `Wait.idle`, `Wait.node`, and `Wait.text` condition
//! evaluation and timeout reason text (issue #158, O13).
#![cfg(feature = "devtools")]

use serde_json::json;
use surface::{Color, Easing, Length, Node, Role, Style, TextMeasurer, Transition};
use surface_app::devtools_wait::{parse_wait_request, NodeWaitState, WaitCondition};
use surface_app::{Application, Event, ImeEvent, Runtime, View};
use surface_devtools_protocol::{ErrorCode, WAIT_DEFAULT_TIMEOUT_MS, WAIT_MAX_TIMEOUT_MS};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.2)
    }
}

#[derive(Clone, Debug)]
enum Msg {
    ToggleTransition,
    OpenModal,
    CloseModal,
    SetText(String),
}

struct App {
    toggled: bool,
    modal: bool,
    input: String,
    show_badge: bool,
}

impl Application for App {
    type Message = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::ToggleTransition => self.toggled = !self.toggled,
            Msg::OpenModal => self.modal = true,
            Msg::CloseModal => self.modal = false,
            Msg::SetText(t) => self.input = t,
        }
    }

    fn view(&self) -> View<Msg> {
        let box_style = Style {
            width: Length::Px(100.),
            height: Length::Px(40.),
            background: if self.toggled {
                Color::rgb(200, 0, 0)
            } else {
                Color::rgb(0, 0, 200)
            },
            transition: Some(Transition {
                duration_ms: 100.,
                easing: Easing::Linear,
            }),
            ..Default::default()
        };

        let mut children = vec![
            View::new(Node::new(Role::Button, "Go").id("go")).on_press(Msg::ToggleTransition),
            View::new(
                Node::new(Role::Button, "Disabled Btn")
                    .id("dis")
                    .disabled(true),
            ),
            View::new(Node::new(Role::Group, "Box").id("box").styled(box_style)),
            View::new(
                Node::new(Role::TextInput, "Search")
                    .id("field")
                    .text(&self.input),
            )
            .on_input(Msg::SetText),
        ];
        if self.show_badge {
            children.push(View::new(Node::new(Role::Text, "Ready Now").id("badge")));
        }
        if self.modal {
            children.push(
                View::new(Node::new(Role::Dialog, "Confirm").id("modal"))
                    .modal(Msg::CloseModal)
                    .children([View::new(Node::new(Role::Button, "Close").id("close"))
                        .on_press(Msg::CloseModal)]),
            );
        }
        View::new(Node::new(Role::Group, "Root").id("root")).children(children)
    }
}

fn runtime() -> Runtime<App> {
    Runtime::new(App {
        toggled: false,
        modal: false,
        input: "hello".into(),
        show_badge: true,
    })
    .unwrap()
}

// Row 1: Runtime::is_idle reports no layout, needs_frame, queued messages, and redraw pending.
#[test]
fn is_idle_reports_every_non_idle_reason() {
    let mut rt = runtime();

    // Before first render -> no layout.
    let reason = rt.is_idle().unwrap_err();
    assert!(
        reason.as_str().contains("no layout"),
        "expected 'no layout', got: {reason}"
    );

    rt.set_time(1000.);
    rt.render(400., 300., &mut FixedMetrics).unwrap();
    assert!(rt.is_idle().is_ok());

    // Redraw pending checked by wait_status.
    let reason = rt.wait_status(&WaitCondition::Idle, true).unwrap_err();
    assert!(
        reason.as_str().contains("redraw pending"),
        "expected 'redraw pending', got: {reason}"
    );

    // Running transition -> needs_frame true.
    rt.activate("go").unwrap();
    rt.render(400., 300., &mut FixedMetrics).unwrap();
    let reason = rt.is_idle().unwrap_err();
    assert!(
        reason.as_str().contains("needs_frame"),
        "expected 'needs_frame', got: {reason}"
    );

    // After transition finishes -> idle again.
    rt.set_time(1100.);
    rt.render(400., 300., &mut FixedMetrics).unwrap();
    assert!(rt.is_idle().is_ok());

    // Queued message -> queue has 1 messages.
    rt.queue().post(Msg::ToggleTransition);
    let reason = rt.is_idle().unwrap_err();
    assert!(
        reason.as_str().contains("queue"),
        "expected 'queue', got: {reason}"
    );
}

// Row 2 & Row 3: Node and text conditions + descriptive timeout reasons.
#[test]
fn node_and_text_conditions_with_reasons() {
    let mut rt = runtime();
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    // Present & Absent.
    assert!(rt
        .wait_status(
            &WaitCondition::Node {
                id: "go".into(),
                state: NodeWaitState::Present,
            },
            false
        )
        .is_ok());
    assert!(rt
        .wait_status(
            &WaitCondition::Node {
                id: "missing".into(),
                state: NodeWaitState::Absent,
            },
            false
        )
        .is_ok());
    let reason = rt
        .wait_status(
            &WaitCondition::Node {
                id: "missing".into(),
                state: NodeWaitState::Present,
            },
            false,
        )
        .unwrap_err();
    assert!(reason.as_str().contains("missing") && reason.as_str().contains("absent"));

    // Enabled vs Disabled.
    assert!(rt
        .wait_status(
            &WaitCondition::Node {
                id: "dis".into(),
                state: NodeWaitState::Disabled,
            },
            false
        )
        .is_ok());
    let reason = rt
        .wait_status(
            &WaitCondition::Node {
                id: "dis".into(),
                state: NodeWaitState::Enabled,
            },
            false,
        )
        .unwrap_err();
    assert!(reason.as_str().contains("dis") && reason.as_str().contains("disabled"));

    // Focused.
    let reason = rt
        .wait_status(
            &WaitCondition::Node {
                id: "field".into(),
                state: NodeWaitState::Focused,
            },
            false,
        )
        .unwrap_err();
    assert!(reason.as_str().contains("not focused"));
    let reply = rt.execute_devtools(surface_devtools_protocol::Request {
        v: surface_devtools_protocol::VERSION,
        id: 1,
        method: "Action.fill".into(),
        params: json!({"id": "field", "value": "hello"}),
    });
    assert!(reply.ok);
    assert!(rt
        .wait_status(
            &WaitCondition::Node {
                id: "field".into(),
                state: NodeWaitState::Focused,
            },
            false
        )
        .is_ok());

    // InScope with open modal.
    rt.apply(Msg::OpenModal).unwrap();
    rt.render(400., 300., &mut FixedMetrics).unwrap();
    assert!(rt
        .wait_status(
            &WaitCondition::Node {
                id: "close".into(),
                state: NodeWaitState::InScope,
            },
            false
        )
        .is_ok());
    let reason = rt
        .wait_status(
            &WaitCondition::Node {
                id: "go".into(),
                state: NodeWaitState::InScope,
            },
            false,
        )
        .unwrap_err();
    assert!(reason.as_str().contains("outside"));
    rt.apply(Msg::CloseModal).unwrap();
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    // Wait.text matching accessible name and text-input display_value (including preedit).
    assert!(rt
        .wait_status(
            &WaitCondition::Text {
                id: Some("badge".into()),
                equals: Some("Ready Now".into()),
                contains: None,
            },
            false
        )
        .is_ok());
    assert!(rt
        .wait_status(
            &WaitCondition::Text {
                id: None,
                equals: None,
                contains: Some("Ready".into()),
            },
            false
        )
        .is_ok());
    // Text input preedit display_value matches Wait.text.
    let reply = rt.execute_devtools(surface_devtools_protocol::Request {
        v: surface_devtools_protocol::VERSION,
        id: 2,
        method: "Action.fill".into(),
        params: json!({"id": "field", "value": "hello"}),
    });
    assert!(reply.ok);
    rt.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    rt.dispatch(Event::Ime(ImeEvent::Preedit {
        text: "世界".into(),
        selection: None,
    }))
    .unwrap();
    assert!(rt
        .wait_status(
            &WaitCondition::Text {
                id: Some("field".into()),
                equals: None,
                contains: Some("世界".into()),
            },
            false
        )
        .is_ok());

    // Parse validation.
    let parsed = parse_wait_request("Wait.idle", &json!({})).unwrap();
    assert_eq!(parsed.timeout_ms, WAIT_DEFAULT_TIMEOUT_MS);
    assert_eq!(
        parse_wait_request("Wait.idle", &json!({"timeout_ms": WAIT_MAX_TIMEOUT_MS + 1}))
            .unwrap_err()
            .0,
        ErrorCode::InvalidParams
    );
    assert_eq!(
        parse_wait_request("Wait.text", &json!({})).unwrap_err().0,
        ErrorCode::InvalidParams
    );
}

#[test]
fn wait_requests_reject_the_wrong_types_and_respect_timeout_boundaries() {
    for (method, params) in [
        ("Wait.text", json!({"id":17,"contains":"ab"})),
        ("Wait.text", json!({"equals":false})),
        ("Wait.idle", json!({"timeout_ms":0})),
        ("Wait.node", json!({"id":"field","state":"unknown"})),
        (
            "Wait.text",
            json!({"contains":"中","timeout_ms":WAIT_MAX_TIMEOUT_MS+1}),
        ),
    ] {
        let (code, reason) = parse_wait_request(method, &params).unwrap_err();
        assert_eq!(code, ErrorCode::InvalidParams);
        assert!(reason.starts_with(method), "{reason}");
    }
    for timeout_ms in [1, WAIT_MAX_TIMEOUT_MS] {
        let req = parse_wait_request(
            "Wait.text",
            &json!({"contains":"中","timeout_ms":timeout_ms}),
        )
        .unwrap();
        assert_eq!(req.timeout_ms, timeout_ms);
        assert!(
            matches!(req.condition, WaitCondition::Text{contains:Some(text),equals:None,id:None} if text=="中")
        );
    }
    assert_eq!(
        parse_wait_request("Wait.missing", &json!({}))
            .unwrap_err()
            .0,
        ErrorCode::UnknownMethod
    );
}
