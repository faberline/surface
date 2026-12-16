//! `DOM.snapshot` and `DOM.query` report the text, size and cursor of a node
//! with a `CellGrid`.
#![cfg(feature = "devtools")]
use serde_json::{json, Value};
use surface::{
    Cell, CellCursor, CellCursorShape, CellFlags, CellGrid, Color, Node, Role, Style, TextMeasurer,
};
use surface_app::{Application, DomExport, Runtime, View};
use surface_devtools_protocol::{Request, RESPONSE_CAP_BYTES, VERSION};

const INK: Color = Color(255, 255, 255, 255);

/// A grid from one string for each row. A CJK character takes two columns.
fn grid(columns: u32, lines: &[&str]) -> CellGrid {
    let mut cells = Vec::new();
    for line in lines {
        let end = cells.len() + columns as usize;
        for character in line.chars() {
            let cell = Cell::new(character, INK, Color::TRANSPARENT);
            if character >= '\u{2e80}' {
                cells.push(cell.flags(CellFlags::WIDE));
                cells.push(Cell::EMPTY);
            } else {
                cells.push(cell);
            }
        }
        assert!(cells.len() <= end, "{line:?} is longer than the grid");
        cells.resize(end, Cell::EMPTY);
    }
    CellGrid::new(columns, lines.len() as u32, cells).unwrap()
}

/// A window with a text node and, optionally, a terminal node.
struct App {
    grid: Option<CellGrid>,
    /// The grid that the next wake shows, as output from a worker does.
    next: Option<CellGrid>,
}
impl Application for App {
    type Message = CellGrid;
    fn update(&mut self, grid: CellGrid) {
        self.grid = Some(grid);
    }
    fn wake(&mut self) {
        if let Some(grid) = self.next.take() {
            self.update(grid);
        }
    }
    fn view(&self) -> View<CellGrid> {
        let mut terminal = Node::new(Role::Group, "Terminal").id("terminal");
        if let Some(grid) = &self.grid {
            terminal = terminal.cell_grid(grid.clone());
        }
        View::new(Node::new(Role::Window, "Window").styled(Style::column())).children(vec![
            View::new(Node::new(Role::Text, "Title").id("title")),
            View::new(terminal),
        ])
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size, size * 1.5)
    }
}

fn runtime(grid: Option<CellGrid>) -> Runtime<App> {
    let mut runtime = Runtime::new(App { grid, next: None }).unwrap();
    runtime.render(320., 240., &mut Metrics).unwrap();
    runtime
}

fn call<A: Application>(runtime: &mut Runtime<A>, method: &str, params: Value) -> Value {
    let reply = runtime.execute_devtools(Request {
        v: VERSION,
        id: 1,
        method: method.into(),
        params,
    });
    assert!(reply.ok, "{method} failed: {:?}", reply.error);
    reply.result.unwrap()
}

fn snapshot<A: Application>(runtime: &mut Runtime<A>) -> Value {
    call(runtime, "DOM.snapshot", json!({}))
}

/// The terminal node is the last of the three nodes.
fn field(result: &Value) -> &Value {
    let node = &result["dom"]["nodes"][2];
    assert_eq!(node["stable_id"], "terminal");
    &node["cell_grid"]
}

fn cursor(column: u32, row: u32, shape: CellCursorShape) -> CellCursor {
    CellCursor {
        column,
        row,
        shape,
        color: INK,
        text_color: Color(0, 0, 0, 255),
    }
}

#[test]
fn the_snapshot_holds_the_size_and_the_text_of_the_grid() {
    // Trailing spaces, CJK wide characters, an empty row and inner spaces.
    let grid = grid(10, &["$ ls   ", "中文 a", "", "  x  y"]);
    let mut runtime = runtime(Some(grid));
    let result = snapshot(&mut runtime);
    assert_eq!(
        *field(&result),
        json!({
            "columns": 10,
            "rows": 4,
            "text": "$ ls\n中文 a\n\n  x  y",
            "cursor": null
        })
    );
    // The result still reads as a DOM export.
    let export: DomExport = serde_json::from_value(result).unwrap();
    assert_eq!(export.dom.nodes.len(), 3);
}

#[test]
fn the_snapshot_holds_the_column_row_and_shape_of_the_cursor() {
    for (shape, name) in [
        (CellCursorShape::Block, "Block"),
        (CellCursorShape::HollowBlock, "HollowBlock"),
        (CellCursorShape::Bar, "Bar"),
        (CellCursorShape::Underline, "Underline"),
    ] {
        let grid = grid(8, &["ab", "cd"]).cursor(Some(cursor(3, 1, shape)));
        let mut runtime = runtime(Some(grid));
        let result = snapshot(&mut runtime);
        assert_eq!(
            field(&result)["cursor"],
            json!({"column": 3, "row": 1, "shape": name})
        );
    }
}

#[test]
fn only_the_grid_node_differs_from_the_dom_export() {
    let mut runtime = runtime(Some(grid(8, &["secret"])));
    let mut result = snapshot(&mut runtime);
    let export = serde_json::to_value(runtime.snapshot()).unwrap();
    assert_ne!(result, export);
    let node = result["dom"]["nodes"][2].as_object_mut().unwrap();
    assert!(node.remove("cell_grid").is_some());
    assert_eq!(result, export);
    // The export without devtools has no grid text.
    assert!(!runtime.export_dom().unwrap().contains("secret"));
}

#[test]
fn a_snapshot_without_a_grid_is_the_dom_export_byte_for_byte() {
    let mut runtime = runtime(None);
    let result = snapshot(&mut runtime);
    let export = serde_json::to_value(runtime.snapshot()).unwrap();
    assert_eq!(
        serde_json::to_string(&result).unwrap(),
        serde_json::to_string(&export).unwrap()
    );
    let query = call(&mut runtime, "DOM.query", json!({"id": "terminal"}));
    assert_eq!(query["matches"][0]["node"], export["dom"]["nodes"][2]);
}

#[test]
fn a_query_returns_the_grid_of_the_matched_node() {
    let mut runtime = runtime(Some(grid(8, &["prompt"])));
    let found = call(&mut runtime, "DOM.query", json!({"id": "terminal"}));
    assert_eq!(found["matches"][0]["node"]["cell_grid"]["text"], "prompt");
    let other = call(&mut runtime, "DOM.query", json!({"id": "title"}));
    assert!(other["matches"][0]["node"].get("cell_grid").is_none());
}

#[test]
fn a_large_cjk_screen_fits_the_response_cap() {
    let line = "中".repeat(125);
    let lines = vec![line.as_str(); 70];
    let grid = grid(250, &lines).cursor(Some(cursor(249, 69, CellCursorShape::Block)));
    let mut runtime = runtime(Some(grid));
    let reply = runtime.execute_devtools(Request {
        v: VERSION,
        id: 1,
        method: "DOM.snapshot".into(),
        params: json!({}),
    });
    assert!(reply.ok);
    let bytes = serde_json::to_vec(&reply).unwrap().len();
    println!("250x70 CJK snapshot reply: {bytes} bytes");
    assert!(bytes > 125 * 70 * 3, "the text is in the reply");
    assert!((bytes as u64) < RESPONSE_CAP_BYTES / 100, "{bytes}");
}

/// Two terminals side by side and, over them, a modal dialog with a third.
struct Split;
impl Application for Split {
    type Message = ();
    fn update(&mut self, (): ()) {}
    fn view(&self) -> View<()> {
        let terminal = |id: &str| {
            View::new(
                Node::new(Role::Group, "Terminal")
                    .id(id)
                    .cell_grid(grid(8, &[id])),
            )
        };
        View::new(Node::new(Role::Window, "Window").styled(Style::column())).children(vec![
            terminal("left"),
            terminal("right"),
            View::new(Node::new(Role::Dialog, "Dialog").id("dialog"))
                .modal(())
                .children([terminal("inner")]),
        ])
    }
}

#[test]
fn each_grid_is_on_its_own_node_also_outside_an_open_modal() {
    let mut runtime = Runtime::new(Split).unwrap();
    runtime.render(320., 240., &mut Metrics).unwrap();
    let result = snapshot(&mut runtime);
    let with_grid: Vec<(&str, &str)> = result["dom"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|node| {
            let text = node.get("cell_grid")?["text"].as_str()?;
            Some((node["stable_id"].as_str()?, text))
        })
        .collect();
    assert_eq!(
        with_grid,
        [("left", "left"), ("right", "right"), ("inner", "inner")]
    );
    for (id, in_scope) in [("left", false), ("right", false), ("inner", true)] {
        let found = call(&mut runtime, "DOM.query", json!({"id": id}));
        assert_eq!(found["matches"][0]["in_scope"], in_scope, "{id}");
        assert_eq!(found["matches"][0]["node"]["cell_grid"]["text"], id);
    }
}

#[test]
fn quotes_nul_cells_and_a_cursor_outside_the_grid_are_reported_as_they_are() {
    let outside = cursor(40, 9, CellCursorShape::Bar);
    let grid = grid(12, &["say \"hi\" \\", "a\0b\0\0"]).cursor(Some(outside));
    let mut runtime = runtime(Some(grid));
    let result = snapshot(&mut runtime);
    assert_eq!(field(&result)["text"], "say \"hi\" \\\na b");
    assert_eq!(
        field(&result)["cursor"],
        json!({"column": 40, "row": 9, "shape": "Bar"})
    );
    let wire = serde_json::to_string(&result).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&wire).unwrap(), result);
}

#[test]
fn a_glyph_after_a_wide_character_is_not_in_the_text() {
    let cell = Cell::new('x', INK, Color::TRANSPARENT);
    let wide = Cell::new('中', INK, Color::TRANSPARENT).flags(CellFlags::WIDE);
    let grid = CellGrid::new(3, 1, vec![wide, cell.clone(), cell]).unwrap();
    let mut runtime = runtime(Some(grid));
    assert_eq!(field(&snapshot(&mut runtime))["text"], "中x");
}

#[cfg(feature = "bridge")]
#[test]
fn the_application_bridge_carries_the_grid() {
    use jet_bridge_protocol::{Command, Outcome, Request, VERSION};

    let mut runtime = runtime(Some(grid(8, &["prompt"])));
    let mut send = |command| {
        let response = runtime.execute_bridge(Request {
            version: VERSION,
            id: 1,
            command,
        });
        match response.outcome {
            Outcome::Ok { result } => result,
            Outcome::Error { code, message } => panic!("{code}: {message}"),
        }
    };
    let result = send(Command::Snapshot);
    assert_eq!(field(&result)["text"], "prompt");
    let found = send(Command::Query {
        id: Some("terminal".into()),
        role: None,
        name: None,
    });
    assert_eq!(found["matches"][0]["node"]["cell_grid"]["text"], "prompt");
}
