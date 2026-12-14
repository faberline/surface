//! Headless tests for `Trace.start`, `Trace.read`, and `Trace.stop` over the
//! devtools protocol (issue #154, O9).
#![cfg(feature = "devtools")]

use serde_json::{json, Value};
use std::cell::Cell;
use std::rc::Rc;
use surface::{Node, Role, TextMeasurer};
use surface_app::{Application, Runtime, View};
use surface_devtools_protocol::{
    ErrorCode, Reply, Request, TraceKind, TraceRecord, DEFAULT_RING_SIZE, METHODS,
    RESPONSE_CAP_BYTES, SCHEMA_DOM, SCHEMA_PAINT, SCHEMA_TRACE, VERSION,
};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.2)
    }
}

#[derive(Clone, Debug)]
enum Msg {
    Bump,
    Big(usize),
}

struct App {
    clicks: u32,
}

impl Application for App {
    type Message = Msg;

    fn update(&mut self, message: Msg) {
        match message {
            Msg::Bump | Msg::Big(_) => self.clicks += 1,
        }
    }

    fn describe(&self, message: &Msg) -> Option<String> {
        match message {
            Msg::Bump => Some(format!("bump:{}", self.clicks)),
            Msg::Big(bytes) => Some("x".repeat(*bytes)),
        }
    }

    fn view(&self) -> View<Msg> {
        let mut root = Node::new(Role::Group);
        root.push(
            Node::new(Role::Button)
                .with_stable_id("bump")
                .with_name(format!("Bump {}", self.clicks))
                .with_size(120., 32.),
        );
        View::new(root).on_press("bump", Msg::Bump)
    }
}

fn step_clock_factory() -> Box<dyn Fn() -> Box<dyn FnMut() -> f64>> {
    Box::new(|| {
        let now = Rc::new(Cell::new(0.0_f64));
        Box::new(move || {
            let t = now.get();
            now.set(t + 1.0);
            t
        })
    })
}

fn runtime_with_clock() -> Runtime<App> {
    let mut rt = Runtime::new(App { clicks: 0 });
    rt.set_trace_clock(step_clock_factory());
    rt.render_extended(400., 300., &mut FixedMetrics).unwrap();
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

fn render(runtime: &mut Runtime<App>) {
    runtime
        .render_extended(400., 300., &mut FixedMetrics)
        .unwrap();
}

// Row 1: Start, act, read, stop.
#[test]
fn start_act_read_stop_lifecycle() {
    let mut rt = runtime_with_clock();

    let started = ok(&mut rt, "Trace.start", json!({}));
    assert_eq!(
        started,
        json!({"started": true, "capacity": DEFAULT_RING_SIZE, "next_seq": 0})
    );

    // Reading an empty trace returns no records and null next_after_seq.
    let empty = ok(&mut rt, "Trace.read", json!({}));
    assert_eq!(empty["records"], json!([]));
    assert!(empty["next_after_seq"].is_null());
    assert_eq!(empty["more"], false);
    assert_eq!(empty["dropped"], 0);

    ok(&mut rt, "Action.activate", json!({"id": "bump"}));
    render(&mut rt);

    let read = ok(&mut rt, "Trace.read", json!({}));
    let records: Vec<TraceRecord> = serde_json::from_value(read["records"].clone())
        .expect("records must decode as surface.trace.v1 TraceRecord");
    assert!(!records.is_empty());
    assert_eq!(read["more"], false);
    assert_eq!(read["dropped"], 0);
    assert_eq!(
        read["next_after_seq"].as_u64(),
        Some(records.last().unwrap().seq)
    );
    // Expected kinds from activate + render.
    assert!(records.iter().any(|r| r.kind == TraceKind::Input));
    assert!(records.iter().any(|r| r.kind == TraceKind::Message));
    assert!(records.iter().any(|r| r.kind == TraceKind::Update));
    assert!(records.iter().any(|r| r.kind == TraceKind::Paint));

    let stopped = ok(&mut rt, "Trace.stop", json!({}));
    assert_eq!(stopped["stopped"], true);
    assert_eq!(stopped["records"].as_u64(), Some(records.len() as u64));

    let (code, message) = err(&mut rt, "Trace.read", json!({}));
    assert_eq!(code, ErrorCode::NotReady);
    assert!(
        message.contains("no trace is running"),
        "unexpected message: {message}"
    );
}

// Row 2: Cursor paging has no gaps and no repeats.
#[test]
fn cursor_paging_has_no_gaps_and_no_repeats() {
    let mut rt = runtime_with_clock();
    ok(&mut rt, "Trace.start", json!({}));
    ok(&mut rt, "Action.activate", json!({"id": "bump"}));
    render(&mut rt);
    ok(&mut rt, "Action.activate", json!({"id": "bump"}));
    render(&mut rt);

    let mut all_seqs = Vec::new();
    let mut cursor: Option<u64> = None;
    loop {
        let params = match cursor {
            Some(after_seq) => json!({"after_seq": after_seq, "limit": 2}),
            None => json!({"limit": 2}),
        };
        let page = ok(&mut rt, "Trace.read", params);
        let records: Vec<TraceRecord> = serde_json::from_value(page["records"].clone()).unwrap();
        assert!(records.len() <= 2);
        assert_eq!(page["dropped"], 0);
        for rec in &records {
            if let Some(prev) = all_seqs.last().copied() {
                assert_eq!(
                    rec.seq,
                    prev + 1,
                    "expected contiguous seq after {prev}, got {}",
                    rec.seq
                );
            }
            all_seqs.push(rec.seq);
        }
        cursor = page["next_after_seq"].as_u64();
        if !page["more"].as_bool().unwrap() {
            break;
        }
    }
    assert!(all_seqs.len() >= 6, "expected multiple pages of records");
    assert_eq!(all_seqs[0], 0);

    // Polling at the tail returns empty with unchanged cursor and 0 dropped.
    let tail = ok(
        &mut rt,
        "Trace.read",
        json!({"after_seq": cursor.unwrap(), "limit": 10}),
    );
    assert_eq!(tail["records"], json!([]));
    assert_eq!(tail["next_after_seq"].as_u64(), cursor);
    assert_eq!(tail["more"], false);
    assert_eq!(tail["dropped"], 0);
}

// Row 3: Ring wrap reports dropped.
#[test]
fn ring_wrap_reports_dropped_records() {
    let mut rt = runtime_with_clock();
    let started = ok(&mut rt, "Trace.start", json!({"capacity": 4}));
    assert_eq!(
        started,
        json!({"started": true, "capacity": 4, "next_seq": 0})
    );

    // Generate well over 4 records into a 4-record ring.
    ok(&mut rt, "Action.activate", json!({"id": "bump"}));
    render(&mut rt);

    let read = ok(&mut rt, "Trace.read", json!({}));
    let records: Vec<TraceRecord> = serde_json::from_value(read["records"].clone()).unwrap();
    assert_eq!(records.len(), 4);
    let dropped = read["dropped"].as_u64().unwrap();
    assert!(dropped > 0, "expected dropped > 0 after ring wrap");
    assert_eq!(
        records[0].seq, dropped,
        "first held seq should equal dropped when after_seq is omitted"
    );

    // Reading with an explicit stale cursor reports exact lost records since after_seq.
    let stale = ok(&mut rt, "Trace.read", json!({"after_seq": 0}));
    assert_eq!(stale["dropped"].as_u64().unwrap(), records[0].seq - 1);

    // Catching up resets dropped to 0.
    let current = ok(
        &mut rt,
        "Trace.read",
        json!({"after_seq": records.last().unwrap().seq}),
    );
    assert_eq!(current["records"], json!([]));
    assert_eq!(current["dropped"], 0);
}

// Row 4: Oversize read returns too_large with max fitting limit.
#[test]
fn oversize_read_returns_too_large_with_limit_hint() {
    let mut rt = runtime_with_clock();
    ok(&mut rt, "Trace.start", json!({"capacity": 1024}));

    // Each Big(128 KiB) message creates a ~128 KiB Message record.
    // 140 messages > 16 MiB - 64 KiB cap.
    for _ in 0..140 {
        rt.apply(Msg::Big(128 * 1024)).unwrap();
    }

    let (code, message) = err(&mut rt, "Trace.read", json!({"limit": 1000}));
    assert_eq!(code, ErrorCode::TooLarge);
    let prefix = "retry with limit <= ";
    let idx = message
        .find(prefix)
        .unwrap_or_else(|| panic!("expected '{prefix}N' in message: {message}"));
    let max_limit: u64 = message[idx + prefix.len()..]
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap()
        .parse()
        .expect("max limit integer");
    assert!(max_limit > 0, "max_limit should be positive");

    // Retrying with the hinted limit succeeds and fits under the cap.
    let page = ok(&mut rt, "Trace.read", json!({"limit": max_limit}));
    let records = page["records"].as_array().unwrap();
    assert_eq!(records.len() as u64, max_limit);
    assert_eq!(page["more"], true);
    let encoded_len = serde_json::to_vec(&page["records"]).unwrap().len() as u64;
    assert!(encoded_len <= RESPONSE_CAP_BYTES - (64 << 10));
}

// Row 5: Double start, missing clock, read/stop before start, invalid params.
#[test]
fn double_start_and_error_cases() {
    // No clock factory -> not_ready.
    let mut no_clock = Runtime::new(App { clicks: 0 });
    let (code, _) = err(&mut no_clock, "Trace.start", json!({}));
    assert_eq!(code, ErrorCode::NotReady);

    let mut rt = runtime_with_clock();

    // Read and stop before start -> not_ready.
    let (code, msg) = err(&mut rt, "Trace.read", json!({}));
    assert_eq!(code, ErrorCode::NotReady);
    assert!(msg.contains("no trace is running"));
    let (code, msg) = err(&mut rt, "Trace.stop", json!({}));
    assert_eq!(code, ErrorCode::NotReady);
    assert!(msg.contains("no trace is running"));

    // Invalid capacity -> invalid_params.
    assert_eq!(
        err(&mut rt, "Trace.start", json!({"capacity": 0})).0,
        ErrorCode::InvalidParams
    );
    assert_eq!(
        err(&mut rt, "Trace.start", json!({"capacity": 65537})).0,
        ErrorCode::InvalidParams
    );

    // Start, record something, then double start -> action_failed ("already started"), ring preserved.
    ok(&mut rt, "Trace.start", json!({"capacity": 64}));
    ok(&mut rt, "Action.activate", json!({"id": "bump"}));
    let before = ok(&mut rt, "Trace.read", json!({}))["records"]
        .as_array()
        .unwrap()
        .len();
    assert!(before > 0);

    let (code, msg) = err(&mut rt, "Trace.start", json!({}));
    assert_eq!(code, ErrorCode::ActionFailed);
    assert!(
        msg.contains("already started"),
        "expected 'already started' in {msg}"
    );

    // Existing records were NOT replaced.
    let after = ok(&mut rt, "Trace.read", json!({}))["records"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(after, before);

    // Invalid limit -> invalid_params.
    assert_eq!(
        err(&mut rt, "Trace.read", json!({"limit": 0})).0,
        ErrorCode::InvalidParams
    );
    assert_eq!(
        err(&mut rt, "Trace.read", json!({"limit": 10001})).0,
        ErrorCode::InvalidParams
    );
}

// Row 7: Capabilities match executor and protocol.
#[test]
fn capabilities_match_executor_and_protocol() {
    let mut rt = runtime_with_clock();
    let result = ok(&mut rt, "Devtools.capabilities", json!({}));
    let caps: surface_devtools_protocol::Capabilities = serde_json::from_value(result).unwrap();

    for expected in ["Trace.start", "Trace.stop", "Trace.read"] {
        assert!(
            caps.methods.iter().any(|m| m == expected),
            "capabilities missing {expected}"
        );
    }
    assert!(caps.domains.iter().any(|d| d == "Trace"));
    assert_eq!(caps.schemas, [SCHEMA_DOM, SCHEMA_TRACE, SCHEMA_PAINT]);

    for method in &caps.methods {
        assert!(
            METHODS.contains(&method.as_str()),
            "protocol METHODS missing {method}"
        );
        let reply = call(&mut rt, method, json!({}));
        if let Some(error) = reply.error {
            assert_ne!(
                error.code,
                ErrorCode::UnknownMethod,
                "executor returned unknown_method for advertised method {method}"
            );
        }
    }
}
