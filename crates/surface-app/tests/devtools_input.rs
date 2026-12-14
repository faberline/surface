//! Headless tests for `Input.dispatch` and the `Event` <-> `InputEvent`
//! conversion (issue #157, O12).
#![cfg(feature = "devtools")]

use serde_json::{json, Value};
use std::cell::Cell;
use std::rc::Rc;
use surface::{Direction, Length, Node, RangeValue, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, View};
use surface_devtools_protocol::{
    EditKey, ErrorCode, ImeEvent, InputEvent, Reply, Request, TraceKind, TraceRecord, VERSION,
};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.2)
    }
}

#[derive(Clone, Debug)]
enum Msg {
    Click,
    OpenModal,
    CloseModal,
    Slider(f64),
    Text(String),
    Context,
}

struct App {
    clicks: u32,
    modal: bool,
    slider: f64,
    text: String,
    contexts: u32,
}

impl Application for App {
    type Message = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Click => self.clicks += 1,
            Msg::OpenModal => self.modal = true,
            Msg::CloseModal => self.modal = false,
            Msg::Slider(v) => self.slider = v,
            Msg::Text(t) => self.text = t,
            Msg::Context => self.contexts += 1,
        }
    }

    fn view(&self) -> View<Msg> {
        let mut children = vec![
            View::new(Node::new(Role::Button, "Click").id("btn").styled(Style {
                width: Length::Px(100.),
                height: Length::Px(32.),
                ..Default::default()
            }))
            .on_press(Msg::Click)
            .on_context_menu(|_| Msg::Context),
            View::new(
                Node::new(Role::Slider, "Volume")
                    .id("slider")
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
                Node::new(Role::TextInput, "Input")
                    .id("field")
                    .text(&self.text)
                    .styled(Style {
                        width: Length::Px(200.),
                        height: Length::Px(32.),
                        ..Default::default()
                    }),
            )
            .on_input(Msg::Text),
            View::new(
                Node::new(Role::Group, "Scroller")
                    .id("scroller")
                    .styled(Style {
                        width: Length::Px(200.),
                        height: Length::Px(80.),
                        clip: true,
                        direction: Direction::Column,
                        ..Default::default()
                    }),
            )
            .children((0..10).map(|i| {
                View::new(
                    Node::new(Role::Text, format!("Item {i}"))
                        .id(format!("item-{i}"))
                        .text(format!("Item {i}"))
                        .styled(Style {
                            width: Length::Px(180.),
                            height: Length::Px(30.),
                            ..Default::default()
                        }),
                )
            })),
        ];

        if self.modal {
            children.push(
                View::new(Node::new(Role::Dialog, "Modal").id("modal").styled(Style {
                    width: Length::Px(120.),
                    height: Length::Px(80.),
                    ..Default::default()
                }))
                .modal(Msg::CloseModal)
                .children([View::new(Node::new(Role::Button, "Close").id("close"))
                    .on_press(Msg::CloseModal)]),
            );
        }

        View::new(Node::new(Role::Group, "Root").id("root").styled(Style {
            direction: Direction::Column,
            width: Length::Px(400.),
            height: Length::Px(400.),
            ..Default::default()
        }))
        .children(children)
    }
}

fn runtime() -> Runtime<App> {
    let mut rt = Runtime::new(App {
        clicks: 0,
        modal: false,
        slider: 0.,
        text: "abc".into(),
        contexts: 0,
    })
    .unwrap();
    rt.set_trace_clock(Box::new(|| {
        let t = Rc::new(Cell::new(0.0_f64));
        Box::new(move || {
            let now = t.get();
            t.set(now + 1.0);
            now
        })
    }));
    rt.render(400., 400., &mut FixedMetrics).unwrap();
    rt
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

fn center(rt: &mut Runtime<App>, id: &str) -> (f32, f32) {
    let snap = ok(rt, "DOM.snapshot", json!({}));
    let nodes = snap["dom"]["nodes"].as_array().unwrap();
    let idx = nodes.iter().position(|n| n["stable_id"] == id).unwrap();
    let b = &snap["layout"]["nodes"][idx]["bounds"];
    let x = (b["x"].as_f64().unwrap() + b["width"].as_f64().unwrap() * 0.5) as f32;
    let y = (b["y"].as_f64().unwrap() + b["height"].as_f64().unwrap() * 0.5) as f32;
    (x, y)
}

// Row 1 & Row 9: Click through Input.dispatch activates button and appears in trace.
#[test]
fn click_through_input_dispatch_activates_and_traces() {
    let mut rt = runtime();
    ok(&mut rt, "Trace.start", json!({}));

    let (x, y) = center(&mut rt, "btn");
    let res = ok(
        &mut rt,
        "Input.dispatch",
        json!({
            "events": [
                {"type": "pointer_down", "x": x, "y": y},
                {"type": "pointer_up", "x": x, "y": y}
            ]
        }),
    );
    assert_eq!(res["handled"], json!([true, true]));
    assert!(res["messages"].as_u64().unwrap() >= 1);
    assert!(res["rejected_at"].is_null());
    assert_eq!(rt.app().clicks, 1);

    // Render after rebuild so hit-testing geometry is current for SecondaryDown.
    rt.render(400., 400., &mut FixedMetrics).unwrap();
    let ctx = ok(
        &mut rt,
        "Input.dispatch",
        json!({"event": {"type": "secondary_down", "x": x, "y": y}}),
    );
    assert_eq!(ctx["handled"], json!([true]));
    assert_eq!(rt.app().contexts, 1);

    // Trace shows the Input records.
    let trace = ok(&mut rt, "Trace.read", json!({}));
    let records: Vec<TraceRecord> = serde_json::from_value(trace["records"].clone()).unwrap();
    assert!(records.iter().any(|r| r.kind == TraceKind::Input));
}

// Row 2: Click outside an open modal does not activate underlying button; dismisses modal.
#[test]
fn click_outside_modal_dismisses_without_activating_underlying_button() {
    let mut rt = runtime();
    rt.apply(Msg::OpenModal).unwrap();
    rt.render(400., 400., &mut FixedMetrics).unwrap();
    assert!(rt.app().modal);

    let (x, y) = center(&mut rt, "btn");
    let res = ok(
        &mut rt,
        "Input.dispatch",
        json!({
            "events": [
                {"type": "pointer_down", "x": x, "y": y},
                {"type": "pointer_up", "x": x, "y": y}
            ]
        }),
    );
    assert!(res["rejected_at"].is_null());
    assert_eq!(rt.app().clicks, 0, "button behind modal must not activate");
    assert!(!rt.app().modal, "outside click should dismiss modal");
}

// Row 3: Drag moves a slider.
#[test]
fn drag_moves_slider() {
    let mut rt = runtime();
    let snap = ok(&mut rt, "DOM.snapshot", json!({}));
    let nodes = snap["dom"]["nodes"].as_array().unwrap();
    let idx = nodes
        .iter()
        .position(|n| n["stable_id"] == "slider")
        .unwrap();
    let b = &snap["layout"]["nodes"][idx]["bounds"];
    let x0 = b["x"].as_f64().unwrap() as f32 + 10.0;
    let x1 = b["x"].as_f64().unwrap() as f32 + 160.0;
    let y = (b["y"].as_f64().unwrap() + b["height"].as_f64().unwrap() * 0.5) as f32;

    ok(
        &mut rt,
        "Input.dispatch",
        json!({
            "events": [
                {"type": "pointer_down", "x": x0, "y": y},
                {"type": "pointer_move", "x": (x0 + x1) * 0.5, "y": y},
                {"type": "pointer_move", "x": x1, "y": y},
                {"type": "pointer_up", "x": x1, "y": y}
            ]
        }),
    );
    assert!(
        rt.app().slider > 50.0,
        "expected slider value > 50 after drag, got {}",
        rt.app().slider
    );
}

// Row 4: Scroll moves a scroll container.
#[test]
fn scroll_moves_scroll_container() {
    let mut rt = runtime();
    let (x, y) = center(&mut rt, "scroller");

    ok(
        &mut rt,
        "Input.dispatch",
        json!({
            "event": {"type": "scroll", "x": x, "y": y, "delta_x": 0.0, "delta_y": 60.0}
        }),
    );
    rt.render(400., 400., &mut FixedMetrics).unwrap();

    let snap = ok(&mut rt, "DOM.snapshot", json!({}));
    let nodes = snap["dom"]["nodes"].as_array().unwrap();
    let idx = nodes
        .iter()
        .position(|n| n["stable_id"] == "scroller")
        .unwrap();
    let scroll_y = snap["dom"]["nodes"][idx]["style"]["scroll_y"]
        .as_f64()
        .unwrap_or(0.0);
    assert!(
        scroll_y > 0.0,
        "expected scroller scroll_y > 0, got {scroll_y}"
    );
}

// Row 5: Text and IME events work through Input.dispatch.
#[test]
fn text_and_ime_events_update_focused_input() {
    let mut rt = runtime();
    let (x, y) = center(&mut rt, "field");
    ok(
        &mut rt,
        "Input.dispatch",
        json!({
            "events": [
                {"type": "pointer_down", "x": x, "y": y},
                {"type": "pointer_up", "x": x, "y": y},
                {"type": "text", "text": "Z"}
            ]
        }),
    );
    assert!(
        rt.app().text.contains('Z'),
        "expected text to contain Z, got {:?}",
        rt.app().text
    );

    // IME preedit + commit.
    ok(
        &mut rt,
        "Input.dispatch",
        json!({
            "events": [
                {"type": "ime", "event": {"type": "begin"}},
                {"type": "ime", "event": {"type": "preedit", "text": "ni", "selection": [0, 2]}},
                {"type": "ime", "event": {"type": "commit", "text": "你"}}
            ]
        }),
    );
    assert!(
        rt.app().text.contains('你'),
        "expected IME commit '你', got {:?}",
        rt.app().text
    );
}

// Row 6: Bad events fail with invalid_params and apply none of the batch.
#[test]
fn bad_events_fail_validation_without_state_change() {
    let mut rt = runtime();
    let (x, y) = center(&mut rt, "btn");

    // Batch with a valid click followed by an out-of-range scroll delta: applies NONE.
    let (code, _) = err(
        &mut rt,
        "Input.dispatch",
        json!({
            "events": [
                {"type": "pointer_down", "x": x, "y": y},
                {"type": "pointer_up", "x": x, "y": y},
                {"type": "scroll", "x": 0.0, "y": 0.0, "delta_x": 0.0, "delta_y": 200000.0}
            ]
        }),
    );
    assert_eq!(code, ErrorCode::InvalidParams);
    assert_eq!(rt.app().clicks, 0, "invalid batch must apply no events");

    // Oversized text (> 64 KiB) rejected.
    let big = "a".repeat(65 * 1024);
    assert_eq!(
        err(
            &mut rt,
            "Input.dispatch",
            json!({"event": {"type": "text", "text": big}})
        )
        .0,
        ErrorCode::InvalidParams
    );

    // Invalid InputValue offsets (mid-UTF-8 char) rejected.
    assert_eq!(
        err(
            &mut rt,
            "Input.dispatch",
            json!({"event": {"type": "input_value", "value": "你好", "anchor": 1, "cursor": 1}})
        )
        .0,
        ErrorCode::InvalidParams
    );

    // > 256 events rejected.
    let too_many: Vec<Value> = (0..257).map(|_| json!({"type": "blur"})).collect();
    assert_eq!(
        err(&mut rt, "Input.dispatch", json!({"events": too_many})).0,
        ErrorCode::InvalidParams
    );

    // Empty events list rejected.
    assert_eq!(
        err(&mut rt, "Input.dispatch", json!({"events": []})).0,
        ErrorCode::InvalidParams
    );
}

// Row 7: Exhaustive Event <-> InputEvent mirror round-trip.
#[test]
fn every_event_variant_round_trips_through_mirror() {
    let samples = vec![
        Event::PointerDown { x: 1., y: 2. },
        Event::SecondaryDown { x: 3., y: 4. },
        Event::PointerUp { x: 5., y: 6. },
        Event::PointerMove { x: 7., y: 8. },
        Event::PointerLeave,
        Event::FocusNext { reverse: true },
        Event::Activate,
        Event::Text("hi".into()),
        Event::Backspace,
        Event::Edit {
            key: surface_app::EditKey::Left,
            extend: true,
            by_word: false,
        },
        Event::Ime(surface_app::ImeEvent::Commit("ok".into())),
        Event::ImeFor {
            id: "f".into(),
            event: surface_app::ImeEvent::Cancel,
        },
        Event::InputValue {
            value: "ab".into(),
            anchor: 0,
            cursor: 2,
        },
        Event::Select {
            anchor: 0,
            cursor: 1,
        },
        Event::Blur,
        Event::Cancel,
        Event::Scroll {
            x: 1.,
            y: 2.,
            delta_x: 0.,
            delta_y: 10.,
        },
        Event::SetValue {
            id: "s".into(),
            value: 0.5,
        },
    ];
    for ev in samples {
        let mirror: InputEvent = surface_app::devtools_input::from_app_event(&ev);
        let back = surface_app::devtools_input::validate_and_convert(&mirror).unwrap();
        assert_eq!(surface_app::devtools_input::from_app_event(&back), mirror);
    }
    // Check EditKey & ImeEvent imports are exercised cleanly.
    let _ = (EditKey::Left, ImeEvent::Begin);
}
