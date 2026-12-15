use surface::{Node, Role, Style, TextMeasurer};
use surface_app::{Application, DomExport, Runtime, View};

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size * 1.5)
    }
}

struct TableApp;

impl Application for TableApp {
    type Message = ();

    fn view(&self) -> View<Self::Message> {
        View::new(
            Node::new(Role::Main, "Workspace")
                .id("main")
                .styled(Style::column()),
        )
        .children([
            View::new(Node::new(Role::Label, "Summary").id("label")),
            View::new(
                Node::new(Role::Table, "Metrics")
                    .id("table")
                    .styled(Style::column()),
            )
            .children([
                View::new(
                    Node::new(Role::Row, "Head")
                        .id("row-head")
                        .styled(Style::row()),
                )
                .children([View::new(
                    Node::new(Role::ColumnHeader, "Metric").id("col-metric"),
                )]),
                View::new(
                    Node::new(Role::Row, "Body")
                        .id("row-body")
                        .styled(Style::row()),
                )
                .children([View::new(
                    Node::new(Role::Cell, "Latency").id("cell-latency"),
                )]),
            ]),
        ])
    }

    fn update(&mut self, _: Self::Message) {}
}

#[test]
fn dom_export_json_includes_table_and_label_roles() {
    let mut runtime = Runtime::new(TableApp).unwrap();
    runtime.render(640., 480., &mut Metrics).unwrap();

    let json = runtime.export_dom().unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    let nodes = value["dom"]["nodes"].as_array().unwrap();

    let expected = [
        ("main", "Main"),
        ("label", "Label"),
        ("table", "Table"),
        ("row-head", "Row"),
        ("col-metric", "ColumnHeader"),
        ("row-body", "Row"),
        ("cell-latency", "Cell"),
    ];

    for (stable_id, role_str) in expected {
        let found = nodes
            .iter()
            .find(|n| n["stable_id"].as_str() == Some(stable_id))
            .unwrap_or_else(|| panic!("missing node {stable_id} in DomExport JSON"));
        assert_eq!(
            found["role"].as_str(),
            Some(role_str),
            "unexpected role JSON for {stable_id}"
        );
    }

    let roundtrip: DomExport = serde_json::from_str(&json).unwrap();
    assert_eq!(roundtrip.dom.nodes.len(), expected.len());
    assert_eq!(runtime.focused(), None);
}
