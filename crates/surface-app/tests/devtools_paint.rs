//! Headless tests for `Paint.displayList`, `DOM.bindings`, and `DOM.scopes`
//! over the devtools protocol (issue #156, O11 Part A).
#![cfg(feature = "devtools")]

use serde_json::{json, Value};
use surface::{Color, Node, RangeValue, Role, Style, TextMeasurer};
use surface_app::{Application, ContextMenu, Roving, Runtime, TextOptions, View};
use surface_devtools_protocol::{ErrorCode, Reply, Request, VERSION};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.2)
    }
}

#[derive(Clone, Debug)]
enum Msg {
    OpenModal,
    CloseModal,
    Input(String),
    Value(f64),
    Key,
    Context,
}

struct App {
    modal: bool,
    text: String,
    slider: f64,
}

impl Application for App {
    type Message = Msg;

    fn update(&mut self, message: Msg) {
        match message {
            Msg::OpenModal => self.modal = true,
            Msg::CloseModal => self.modal = false,
            Msg::Input(value) => self.text = value,
            Msg::Value(value) => self.slider = value,
            Msg::Key | Msg::Context => {}
        }
    }

    fn view(&self) -> View<Msg> {
        let mut children = vec![
            View::new(Node::new(Role::Button, "Open").id("open").style(Style {
                background: Some(Color::rgb(20, 80, 200)),
                ..Default::default()
            }))
            .on_press(Msg::OpenModal)
            .on_context(|_| Some(ContextMenu::new("ctx", vec![]))),
            View::new(
                Node::new(Role::TextInput, "Name")
                    .id("name")
                    .text(&self.text),
            )
            .on_input(Msg::Input)
            .on_key(|_| Some(Msg::Key))
            .text_options(TextOptions {
                read_only: true,
                ..Default::default()
            }),
            View::new(
                Node::new(Role::Slider, "Volume")
                    .id("volume")
                    .range(RangeValue {
                        min: 0.,
                        max: 100.,
                        step: 5.,
                        value: self.slider,
                    }),
            )
            .on_value(Msg::Value),
            View::new(Node::new(Role::Group, "Tabs").id("tabs"))
                .roving(Roving::horizontal(false))
                .children([
                    View::new(Node::new(Role::Tab, "One").id("tab-1")).on_press(Msg::Context)
                ]),
            View::new(Node::new(Role::ScrollArea, "Log").id("log")).stick_to_bottom(),
        ];

        if self.modal {
            children.push(
                View::new(Node::new(Role::Dialog, "Confirm").id("dialog"))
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
        modal: false,
        text: "hello".into(),
        slider: 25.,
    })
    .unwrap()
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

// A1: Paint.displayList matches export_paint and supports owner filter.
#[test]
fn paint_display_list_matches_export_paint_and_filters_owner() {
    let mut rt = runtime();

    // Before first frame -> not_ready ("no current frame").
    let (code, msg) = err(&mut rt, "Paint.displayList", json!({}));
    assert_eq!(code, ErrorCode::NotReady);
    assert!(
        msg.contains("no current frame"),
        "unexpected message: {msg}"
    );

    rt.render(400., 300., &mut FixedMetrics).unwrap();

    let exported: Value = serde_json::from_str(&rt.export_paint().unwrap()).unwrap();
    let got = ok(&mut rt, "Paint.displayList", json!({}));
    assert_eq!(got, exported);
    assert_eq!(got["schema"], "surface.paint.v1");

    // Owner filter returns only ops owned by that stable id.
    let filtered = ok(&mut rt, "Paint.displayList", json!({"owner": "open"}));
    assert_eq!(filtered["schema"], "surface.paint.v1");
    assert_eq!(filtered["viewport"], exported["viewport"]);
    let ops = filtered["ops"].as_array().unwrap();
    assert!(!ops.is_empty(), "expected paint ops for 'open' button");
    for op in ops {
        assert_eq!(op["owner"]["id"], "open");
    }
    let expected_count = exported["ops"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|op| op["owner"]["id"] == "open")
        .count();
    assert_eq!(ops.len(), expected_count);

    // Unknown owner returns empty ops array, not an error.
    let none = ok(
        &mut rt,
        "Paint.displayList",
        json!({"owner": "nonexistent"}),
    );
    assert_eq!(none["ops"], json!([]));
}

// A2: DOM.bindings lists every handler kind, read_only, and stick accurately.
#[test]
fn dom_bindings_lists_all_handler_kinds_and_flags() {
    let mut rt = runtime();
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    // Open modal so a dismiss binding is also present.
    ok(&mut rt, "Action.activate", json!({"id": "open"}));
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    let result = ok(&mut rt, "DOM.bindings", json!({}));
    let bindings = result["bindings"].as_array().unwrap();

    let find = |id: &str| {
        bindings
            .iter()
            .find(|b| b["id"] == id)
            .unwrap_or_else(|| panic!("missing binding for {id} in {bindings:?}"))
    };

    let open = find("open");
    assert_eq!(open["handlers"], json!(["activate", "context"]));
    assert_eq!(open["read_only"], false);
    assert_eq!(open["stick"], false);

    let name = find("name");
    assert_eq!(name["handlers"], json!(["input", "key"]));
    assert_eq!(name["read_only"], true);
    assert_eq!(name["stick"], false);

    let volume = find("volume");
    assert_eq!(volume["handlers"], json!(["value"]));

    let tabs = find("tabs");
    assert_eq!(tabs["handlers"], json!(["roving"]));

    let log = find("log");
    assert_eq!(log["stick"], true);

    let dialog = find("dialog");
    assert_eq!(dialog["handlers"], json!(["dismiss"]));
}

// A3: DOM.scopes reflects modal stack, active scope, restore target, and modal_outside.
#[test]
fn dom_scopes_reflects_modal_stack_and_restore_target() {
    let mut rt = runtime();
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    let before = ok(&mut rt, "DOM.scopes", json!({}));
    assert_eq!(before["scopes"], json!([]));
    assert!(before["active"].is_null());
    assert_eq!(before["modal_outside"], false);

    // Activating "open" focuses it and opens the modal, recording "open" as restore target.
    ok(&mut rt, "Action.activate", json!({"id": "open"}));
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    let opened = ok(&mut rt, "DOM.scopes", json!({}));
    assert_eq!(
        opened["scopes"],
        json!([{"id": "dialog", "restore": "open"}])
    );
    assert_eq!(opened["active"], "dialog");
    assert_eq!(opened["modal_outside"], false);

    // Closing the modal clears the scope stack.
    ok(&mut rt, "Action.activate", json!({"id": "close"}));
    rt.render(400., 300., &mut FixedMetrics).unwrap();

    let closed = ok(&mut rt, "DOM.scopes", json!({}));
    assert_eq!(closed["scopes"], json!([]));
    assert!(closed["active"].is_null());
}
