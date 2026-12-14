//! Headless tests for `DOM.style` (declared vs presented style during motion
//! transitions) over the devtools protocol (issue #156, O11 Part C).
#![cfg(feature = "devtools")]

use serde_json::{json, Value};
use surface::{Color, Easing, Length, Node, Role, Style, TextMeasurer, Transition};
use surface_app::{Application, Runtime, View};
use surface_devtools_protocol::{ErrorCode, Reply, Request, VERSION};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.2)
    }
}

const FROM: Color = Color(0, 100, 20, 255);
const TO: Color = Color(200, 0, 40, 255);
const MID: Color = Color(100, 50, 30, 255);

#[derive(Clone, Debug)]
enum Msg {
    Toggle,
}

struct App {
    toggled: bool,
}

impl Application for App {
    type Message = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Toggle => self.toggled = !self.toggled,
        }
    }

    fn view(&self) -> View<Msg> {
        let box_style = Style {
            width: Length::Px(100.),
            height: Length::Px(40.),
            background: if self.toggled { TO } else { FROM },
            transition: Some(Transition {
                duration_ms: 100.,
                easing: Easing::Linear,
            }),
            ..Default::default()
        };

        View::new(Node::new(Role::Group, "Root").id("root")).children([
            View::new(Node::new(Role::Button, "Toggle").id("toggle")).on_press(Msg::Toggle),
            View::new(Node::new(Role::Group, "Box").id("box").styled(box_style)),
        ])
    }
}

fn call(runtime: &mut Runtime<App>, method: &str, params: Value) -> Reply {
    runtime.execute_devtools(Request {
        v: VERSION,
        id: 1,
        method: method.into(),
        params,
    })
}

fn ok(runtime: &mut Runtime<App>, method: &str, params: Value) -> Value {
    let reply = call(runtime, method, params);
    assert!(reply.ok, "{method} failed: {reply:?}");
    reply.result.unwrap()
}

fn err(runtime: &mut Runtime<App>, method: &str, params: Value) -> (ErrorCode, String) {
    let reply = call(runtime, method, params);
    assert!(!reply.ok, "{method} succeeded: {reply:?}");
    let body = reply.error.unwrap();
    (body.code, body.message)
}

// C1: Presented differs from declared mid-transition; animating is true only while transitioning.
#[test]
fn presented_style_differs_from_declared_mid_transition() {
    let mut rt = Runtime::new(App { toggled: false }).unwrap();
    rt.set_time(1000.);
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    // At rest: declared == presented and animating == false.
    let at_rest = ok(&mut rt, "DOM.style", json!({"id": "box"}));
    assert_eq!(at_rest["id"], "box");
    assert_eq!(at_rest["animating"], false);
    assert_eq!(at_rest["declared"], at_rest["presented"]);
    let declared_style: Style = serde_json::from_value(at_rest["declared"].clone()).unwrap();
    assert_eq!(declared_style.background, FROM);

    // Trigger transition at t=1000, render start frame, then advance to midpoint t=1050.
    ok(&mut rt, "Action.activate", json!({"id": "toggle"}));
    rt.render(400., 300., &mut FixedMetrics).unwrap();
    rt.set_time(1050.);
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    let mid = ok(&mut rt, "DOM.style", json!({"id": "box"}));
    assert_eq!(mid["id"], "box");
    assert_eq!(mid["animating"], true);
    let mid_declared: Style = serde_json::from_value(mid["declared"].clone()).unwrap();
    let mid_presented: Style = serde_json::from_value(mid["presented"].clone()).unwrap();
    assert_eq!(mid_declared.background, TO);
    assert_eq!(mid_presented.background, MID);
    // Only the transitioned field differs.
    let mut normalized = mid_presented.clone();
    normalized.background = mid_declared.background;
    assert_eq!(normalized, mid_declared);

    // After transition completes at t=1100: declared == presented and animating == false.
    rt.set_time(1100.);
    rt.render(400., 300., &mut FixedMetrics).unwrap();
    let done = ok(&mut rt, "DOM.style", json!({"id": "box"}));
    assert_eq!(done["animating"], false);
    assert_eq!(done["declared"], done["presented"]);
    let done_presented: Style = serde_json::from_value(done["presented"].clone()).unwrap();
    assert_eq!(done_presented.background, TO);
}

// C2: Unknown id returns missing_node and no current frame returns not_ready.
#[test]
fn unknown_id_and_no_frame_return_expected_errors() {
    let mut rt = Runtime::new(App { toggled: false }).unwrap();

    // Before first render -> not_ready ("no current frame").
    let (code, msg) = err(&mut rt, "DOM.style", json!({"id": "box"}));
    assert_eq!(code, ErrorCode::NotReady);
    assert!(
        msg.contains("no current frame"),
        "unexpected message: {msg}"
    );

    rt.render(400., 300., &mut FixedMetrics).unwrap();

    // Unknown id -> missing_node.
    let (code, _) = err(&mut rt, "DOM.style", json!({"id": "does-not-exist"}));
    assert_eq!(code, ErrorCode::MissingNode);

    // Missing required id param -> invalid_params.
    let (code, _) = err(&mut rt, "DOM.style", json!({}));
    assert_eq!(code, ErrorCode::InvalidParams);
}
