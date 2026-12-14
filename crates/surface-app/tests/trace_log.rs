//! Log facade bridge into the trace ring (issue #161, O16).
//! Own test binary because `log::set_logger` is process-global.
#![cfg(feature = "devtools")]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Once;
use surface::testing::FixedMetrics;
use surface::{Length, Node, Role, Style};
use surface_app::trace::{install_logger, LogSink, RecordKind, Recorder};
use surface_app::{Application, Event, Runtime, View};
use surface_devtools_protocol::{Request, TraceKind, TraceRecord};

static INIT: Once = Once::new();

fn ensure_logger() {
    INIT.call_once(|| {
        install_logger(log::LevelFilter::Warn).expect("install Surface LogSink logger");
    });
    // Reset to Warn before each test; tests run sequentially via `--test-threads=1`
    // or use unique targets, and we explicitly set max_level per test.
}

#[derive(Clone)]
enum Msg {
    Bump,
}

struct App {
    n: u32,
}

impl Application for App {
    type Message = Msg;

    fn update(&mut self, Msg::Bump: Msg) {
        self.n += 1;
        log::warn!(target: "app_update", "bumped to {}", self.n);
    }

    fn view(&self) -> View<Msg> {
        View::new(Node::new(Role::Window, "LogTest").styled(Style::column())).children([View::new(
            Node::new(Role::Button, "OK")
                .id("ok")
                .styled(Style::default().height(Length::Px(40.))),
        )
        .on_press(Msg::Bump)])
    }
}

fn new_traced_runtime() -> (Runtime<App>, Rc<Cell<f64>>) {
    let clock = Rc::new(Cell::new(0.0));
    let c = Rc::clone(&clock);
    let mut rt = Runtime::new(App { n: 0 }).unwrap();
    rt.attach_trace(Recorder::new(Box::new(move || {
        let now = c.get();
        c.set(now + 1.0);
        now
    })));
    rt.render(320., 240., &mut FixedMetrics).unwrap();
    (rt, clock)
}

// Rows 1, 2, 4, 5, 6 in one deterministic test binary so process-global max_level
// never races across parallel test threads.
#[test]
fn log_facade_order_filter_overflow_multithread_and_wire_form() {
    ensure_logger();

    // --- Row 1 & Row 2: Order + level filter ---
    log::set_max_level(log::LevelFilter::Warn);
    let (mut rt, _clock) = new_traced_runtime();
    // Drain any prior buffered lines.
    rt.render(320., 240., &mut FixedMetrics).unwrap();

    log::info!(target: "filtered_out", "should not appear at Warn");
    log::warn!(target: "before_click", "pre-click warning");
    rt.dispatch(Event::PointerDown { x: 10., y: 10. }).unwrap();
    rt.dispatch(Event::PointerUp { x: 10., y: 10. }).unwrap();
    rt.render(320., 240., &mut FixedMetrics).unwrap();

    let records: Vec<_> = rt.trace().unwrap().records_after(None).collect();
    let log_records: Vec<_> = records
        .iter()
        .filter(|r| r.kind() == RecordKind::Log)
        .collect();
    assert!(
        log_records
            .iter()
            .all(|r| r.id() != Some("filtered_out")),
        "info record must be filtered out at Warn"
    );
    let pre_idx = records
        .iter()
        .position(|r| r.kind() == RecordKind::Log && r.id() == Some("before_click"))
        .expect("pre-click log missing");
    let update_idx = records
        .iter()
        .position(|r| r.kind() == RecordKind::Log && r.id() == Some("app_update"))
        .expect("update log missing");
    let paint_idx = records
        .iter()
        .rposition(|r| r.kind() == RecordKind::Paint)
        .expect("paint record missing");
    assert!(
        pre_idx < update_idx && update_idx < paint_idx,
        "expected pre_click ({pre_idx}) < app_update ({update_idx}) < paint ({paint_idx})"
    );

    // --- Row 6: Wire form + Trace.read kinds: ["Log"] filter ---
    let reply = rt.execute_devtools(Request {
        v: 1,
        id: 1,
        method: "Trace.read".into(),
        params: serde_json::json!({ "kinds": ["Log"] }),
    });
    assert!(reply.error.is_none(), "Trace.read error: {:?}", reply.error);
    let result = reply.result.unwrap();
    let wire_records: Vec<TraceRecord> =
        serde_json::from_value(result["records"].clone()).unwrap();
    assert!(!wire_records.is_empty());
    assert!(wire_records.iter().all(|r| r.kind == TraceKind::Log));
    assert!(wire_records
        .iter()
        .any(|r| r.data["target"] == "app_update" && r.data["level"] == "WARN"));

    // --- Row 4: Sink overflow is counted (5000 lines into capacity 1024) ---
    let dropped_before = LogSink::global().dropped();
    for i in 0..5000 {
        log::warn!(target: "overflow", "line {i}");
    }
    let dropped_after = LogSink::global().dropped();
    assert!(
        dropped_after - dropped_before >= 3976,
        "expected >= 3976 dropped lines, got {}",
        dropped_after - dropped_before
    );
    // Drain into runtime.
    rt.render(320., 240., &mut FixedMetrics).unwrap();

    // --- Row 5: Another thread can log safely ---
    let mut handles = Vec::new();
    for t in 0..4 {
        handles.push(std::thread::spawn(move || {
            for i in 0..25 {
                log::warn!(target: "worker_thread", "t{t}-{i}");
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    rt.render(320., 240., &mut FixedMetrics).unwrap();
    let worker_count = rt
        .trace()
        .unwrap()
        .records_after(None)
        .filter(|r| r.kind() == RecordKind::Log && r.id() == Some("worker_thread"))
        .count();
    assert_eq!(worker_count, 100);
}
