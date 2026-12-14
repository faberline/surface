//! Headless tests for `Layout.textLines` over the devtools protocol
//! (issue #156, O11 Part B).
#![cfg(feature = "devtools")]

use serde_json::{json, Value};
use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Runtime, View};
use surface_devtools_protocol::{ErrorCode, Reply, Request, VERSION};

struct FixedMetrics;
impl TextMeasurer for FixedMetrics {
    fn measure(&mut self, text: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let char_w = size * 0.5;
        let line_h = size * 1.5;
        let mut max_w = 0.0_f32;
        let mut x = 0.0_f32;
        let mut lines = 1usize;
        for ch in text.chars() {
            if ch == '\n' {
                max_w = max_w.max(x);
                x = 0.0;
                lines += 1;
                continue;
            }
            if width.is_some_and(|limit| x + char_w > limit) && x > 0.0 {
                max_w = max_w.max(x);
                x = 0.0;
                lines += 1;
            }
            x += char_w;
        }
        max_w = max_w.max(x);
        (max_w, lines as f32 * line_h)
    }
}

struct App {
    para: String,
    cjk: String,
    para_width: f32,
}

impl Application for App {
    type Message = ();
    fn update(&mut self, (): ()) {}

    fn view(&self) -> View<()> {
        View::new(Node::new(Role::Group, "Root").id("root")).children([
            View::new(
                Node::new(Role::Text, "Paragraph")
                    .id("para")
                    .text(&self.para)
                    .styled(Style {
                        width: Length::Px(self.para_width),
                        ..Default::default()
                    }),
            ),
            View::new(
                Node::new(Role::Text, "CJK")
                    .id("cjk")
                    .text(&self.cjk)
                    .styled(Style {
                        width: Length::Px(64.0),
                        ..Default::default()
                    }),
            ),
        ])
    }
}

fn call_measured(
    runtime: &mut Runtime<App>,
    measurer: &mut FixedMetrics,
    method: &str,
    params: Value,
) -> Reply {
    runtime.execute_devtools_measured(
        Request {
            v: VERSION,
            id: 1,
            method: method.into(),
            params,
        },
        measurer,
    )
}

fn ok_measured(
    runtime: &mut Runtime<App>,
    measurer: &mut FixedMetrics,
    method: &str,
    params: Value,
) -> Value {
    let reply = call_measured(runtime, measurer, method, params);
    assert!(reply.ok, "{method} failed: {reply:?}");
    reply.result.unwrap()
}

// B1: Wrapped paragraph line boxes match text_layout_styled at laid-out width.
#[test]
fn wrapped_paragraph_line_boxes_match_laid_out_width() {
    let mut metrics = FixedMetrics;
    let text = "abcdefghij1234567890";
    let mut rt = Runtime::new(App {
        para: text.into(),
        cjk: "中文".into(),
        para_width: 80.0,
    })
    .unwrap();

    // Without a measurer, execute_devtools returns not_ready ("no measurer").
    let unmeasured = rt.execute_devtools(Request {
        v: VERSION,
        id: 1,
        method: "Layout.textLines".into(),
        params: json!({"id": "para"}),
    });
    assert!(!unmeasured.ok);
    let err = unmeasured.error.unwrap();
    assert_eq!(err.code, ErrorCode::NotReady);
    assert!(
        err.message.contains("no measurer"),
        "unexpected message: {}",
        err.message
    );

    // Before first frame, measured call returns not_ready ("no current frame").
    let no_frame = call_measured(
        &mut rt,
        &mut metrics,
        "Layout.textLines",
        json!({"id": "para"}),
    );
    assert!(!no_frame.ok);
    assert_eq!(no_frame.error.unwrap().code, ErrorCode::NotReady);

    rt.render(400., 300., &mut metrics).unwrap();

    // Unknown id returns missing_node.
    let missing = call_measured(
        &mut rt,
        &mut metrics,
        "Layout.textLines",
        json!({"id": "nope"}),
    );
    assert!(!missing.ok);
    assert_eq!(missing.error.unwrap().code, ErrorCode::MissingNode);

    // Querying para at width 80 wraps across multiple lines.
    let res = ok_measured(
        &mut rt,
        &mut metrics,
        "Layout.textLines",
        json!({"id": "para"}),
    );
    let nodes = res["nodes"].as_array().unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0]["id"], "para");
    let lines = nodes[0]["lines"].as_array().unwrap();
    assert!(
        lines.len() >= 2,
        "expected wrapped paragraph to have >= 2 lines, got {lines:?}"
    );

    // Verify contiguous byte ranges and monotonic vertical bounds + valid baseline.
    let mut prev_end = 0usize;
    let mut prev_y = -1.0_f64;
    for line in lines {
        let start = line["text_range"][0].as_u64().unwrap() as usize;
        let end = line["text_range"][1].as_u64().unwrap() as usize;
        assert_eq!(start, prev_end);
        assert!(end > start);
        prev_end = end;

        let bounds = &line["bounds"];
        let y = bounds["y"].as_f64().unwrap();
        let h = bounds["height"].as_f64().unwrap();
        let w = bounds["width"].as_f64().unwrap();
        let baseline = line["baseline"].as_f64().unwrap();
        assert!(y > prev_y);
        assert!(
            w > 0.0 && w <= 80.5,
            "line width {w} exceeded node width 80"
        );
        assert!(h > 0.0);
        assert!(baseline >= y && baseline <= y + h);
        prev_y = y;
    }
    assert_eq!(prev_end, text.len());

    // Omitting id returns all text nodes.
    let all = ok_measured(&mut rt, &mut metrics, "Layout.textLines", json!({}));
    let all_nodes = all["nodes"].as_array().unwrap();
    assert!(all_nodes.iter().any(|n| n["id"] == "para"));
    assert!(all_nodes.iter().any(|n| n["id"] == "cjk"));
}

// B2: CJK and emoji byte ranges land on UTF-8 char/grapheme boundaries.
#[test]
fn cjk_and_emoji_ranges_are_valid_utf8_boundaries() {
    let mut metrics = FixedMetrics;
    let cjk = "中文測試換行🚀✨";
    let mut rt = Runtime::new(App {
        para: "ok".into(),
        cjk: cjk.into(),
        para_width: 200.0,
    })
    .unwrap();
    rt.render(400., 300., &mut metrics).unwrap();

    let res = ok_measured(
        &mut rt,
        &mut metrics,
        "Layout.textLines",
        json!({"id": "cjk"}),
    );
    let lines = res["nodes"][0]["lines"].as_array().unwrap();
    assert!(!lines.is_empty());

    let mut reconstructed = String::new();
    for line in lines {
        let start = line["text_range"][0].as_u64().unwrap() as usize;
        let end = line["text_range"][1].as_u64().unwrap() as usize;
        assert!(
            cjk.is_char_boundary(start),
            "start {start} not char boundary"
        );
        assert!(cjk.is_char_boundary(end), "end {end} not char boundary");
        reconstructed.push_str(&cjk[start..end]);
    }
    assert_eq!(reconstructed, cjk);
}
